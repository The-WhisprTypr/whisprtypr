import { Trash2 } from "@/components/icons";
import { Btn, IconBtn, Notice, Progress, Row } from "@/components/page";
import { dictationError } from "@/lib/errors";
import { cancelModelDownload, deleteModel, downloadModel, onDownloadProgress } from "@/lib/voice-api";
import { useAppStore } from "@/store";
import { useEffect, useState, type ReactNode } from "react";

/** A row that downloads one of the built-in AI models and deletes it again. Part of Pro. */
export function ModelRow({ model, size, name, title, text, ready, onChange, onReady, children }: {
  model: string; size: string;
  /** As in "Delete the built-in AI". */
  name: string;
  title: ReactNode; text: ReactNode; ready: boolean;
  /** After a download or a deletion. */
  onChange: () => Promise<void> | void;
  onReady?: () => void;
  /** Shown once it is there. */
  children?: ReactNode;
}) {
  const pro = useAppStore((s) => s.pro);
  const [percent, setPercent] = useState<number | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    // Also picks up a download that was started before the user looked at another page.
    const subscription = onDownloadProgress((progress) => {
      if (progress.model_id === model) setPercent(progress.percentage);
    });
    return () => {
      subscription.then((unlisten) => unlisten()).catch(() => {});
    };
  }, [model]);

  const get = async () => {
    setPercent(0);
    setProblem(null);
    try {
      await downloadModel(model);
      await onChange();
      onReady?.();
    } catch (error) {
      const message = dictationError(error);
      if (!/cancelled/i.test(message)) setProblem(message);
    } finally {
      setPercent(null);
    }
  };
  const remove = async () => {
    try {
      await deleteModel(model);
      await onChange();
    } catch (error) {
      setProblem(dictationError(error));
    }
  };

  return (
    <Row
      title={title}
      text={text}
      below={
        percent !== null && !ready ? (
          <div className="flex items-center gap-3">
            <Progress percent={percent} />
            <span className="text-[13px] tabular-nums text-body-muted w-10 text-right">{Math.floor(percent)}%</span>
            <Btn kind="quiet" onClick={() => cancelModelDownload(model)}>Cancel</Btn>
          </div>
        ) : (
          problem && <Notice kind="error">{problem}</Notice>
        )
      }
    >
      {ready ? (
        <>
          {children}
          <IconBtn label={`Delete ${name}`} danger onClick={remove}><Trash2 className="h-4 w-4" /></IconBtn>
        </>
      ) : (
        percent === null && <Btn kind="main" onClick={get} disabled={!pro}>Download, {size}</Btn>
      )}
    </Row>
  );
}
