"""Makes src-tauri/tests/fixtures/tiny-editor: a language model of a few kilobytes that always says
the same sentence. It has the inputs and outputs of the real one, so the test checks how the app
feeds it (cache, attention mask, positions, end of text) without a big download.

pip install onnx numpy "tokenizers<1"
"""
import json, sys
import numpy as np, onnx
from onnx import TensorProto as T, helper as h, numpy_helper as n
from tokenizers import Tokenizer, models
from tokenizers.decoders import ByteLevel as Decoder
from tokenizers.pre_tokenizers import ByteLevel

out = sys.argv[1]
special = ["<|im_start|>", "<|im_end|>", "<|endoftext|>"]
letters = sorted(ByteLevel.alphabet())
vocab = {t: i for i, t in enumerate(special + letters)}
tok = Tokenizer(models.BPE(vocab=vocab, merges=[]))
tok.pre_tokenizer = ByteLevel(add_prefix_space=False, use_regex=False)
tok.decoder = Decoder()
tok.add_special_tokens(special)
tok.save(f"{out}/tokenizer.json")
size, heads, width = len(vocab), 2, 4
json.dump({"model_type": "qwen2", "num_hidden_layers": 1, "num_key_value_heads": heads, "num_attention_heads": 2, "hidden_size": heads * width}, open(f"{out}/config.json", "w"))

# Each letter of the answer is followed by the next one, whatever came before.
answer = "Send it."
ids = tok.encode(answer).ids
table = np.zeros((size, size), np.float32)
previous = vocab["\u010a"]  # the line break that ends the prompt
for i in ids + [vocab["<|im_end|>"]]:
    assert table[previous].max() == 0, "a letter may occur once only"
    table[previous, i] = 1
    previous = i

nodes = [
    h.make_node("Gather", ["table", "input_ids"], ["looked_up"]),
    # Every row of the cache has to fit the mask, and positions have to go on where they stopped.
    h.make_node("Cast", ["position_ids"], ["places"], to=T.FLOAT),
    h.make_node("Unsqueeze", ["places", "one_three"], ["p4"]),
    h.make_node("Expand", ["p4", "cache_shape"], ["now"]),
    h.make_node("Concat", ["past_key_values.0.key", "now"], ["present.0.key"], axis=2),
    h.make_node("Concat", ["past_key_values.0.value", "now"], ["present.0.value"], axis=2),
    h.make_node("Cast", ["attention_mask"], ["mask"], to=T.FLOAT),
    h.make_node("ReduceMax", ["present.0.key"], ["highest"], axes=[1, 2, 3], keepdims=0),
    h.make_node("ReduceSum", ["mask"], ["count"], keepdims=0),
    h.make_node("Sub", ["count", "highest"], ["left"]),  # count - (count - 1) = 1 when all fits
    h.make_node("Reshape", ["left", "scalar"], ["factor"]),
    h.make_node("Sub", ["two", "factor"], ["f2"]),
    h.make_node("Mul", ["factor", "f2"], ["f3"]),  # 1 only if factor is 1, else 0 or negative
    h.make_node("Mul", ["looked_up", "f3"], ["logits"]),
]
text = lambda name, t, shape: h.make_tensor_value_info(name, t, shape)
cache = lambda name: text(name, T.FLOAT, ["b", heads, f"{name}_n", width])
graph = h.make_graph(
    nodes, "tiny",
    [text("input_ids", T.INT64, ["b", "s"]), text("attention_mask", T.INT64, ["b", "a"]), text("position_ids", T.INT64, ["b", "s"]),
     cache("past_key_values.0.key"), cache("past_key_values.0.value")],
    [text("logits", T.FLOAT, ["b", "s", size]), cache("present.0.key"), cache("present.0.value")],
    [n.from_array(table, "table"), n.from_array(np.array([1, 3]), "one_three"), n.from_array(np.array([1, heads, 1, width]), "cache_shape"),
     n.from_array(np.array([], np.int64), "scalar"), n.from_array(np.float32(2), "two")],
)
model = h.make_model(graph, opset_imports=[h.make_opsetid("", 13)])
model.ir_version = 8
onnx.checker.check_model(model)
onnx.save(model, f"{out}/model.onnx")
