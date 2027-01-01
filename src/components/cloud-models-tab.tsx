import { Btn, Row, Section, Tag } from "@/components/page";
import { ProviderKey, type Provider } from "@/components/provider-key";
import { deleteCloudProvider, saveCloudProvider, testCloudConnection } from "@/lib/cloud-api";
import { useAppStore } from "@/store";
import type { WhisperModel } from "@/types";

const PROVIDERS: Provider[] = [
  { id: "groq", name: "Groq", text: "The quickest one.", placeholder: "gsk_...", keyUrl: "https://console.groq.com/keys" },
  { id: "openai", name: "OpenAI", text: "Good in many languages.", placeholder: "sk-...", keyUrl: "https://platform.openai.com/api-keys" },
  { id: "deepgram", name: "Deepgram", text: "Can label who is speaking in a recording.", placeholder: "Your Deepgram key", keyUrl: "https://console.deepgram.com" },
  { id: "mistral", name: "Mistral", text: "Strong in European languages.", placeholder: "Your Mistral key", keyUrl: "https://console.mistral.ai/api-keys" },
  { id: "custom", name: "Your own server", text: "Anything that speaks the OpenAI format, such as LocalAI or vLLM.", placeholder: "Optional", keyUrl: "" },
];

interface CloudModelsTabProps {
  cloudModels: WhisperModel[];
  selectedModel: WhisperModel | null;
  onSelectModel: (model: WhisperModel) => void;
  isBusy: boolean;
}

/** Speech services the user has a key for. */
export function CloudModelsTab({ cloudModels, selectedModel, onSelectModel, isBusy }: CloudModelsTabProps) {
  const { cloudProviders, refreshCloudProviders } = useAppStore();
  const usable = cloudModels.filter((m) => cloudProviders.find((p) => p.id === m.provider)?.configured);

  return (
    <>
      {usable.length > 0 && (
        <Section title="Models you can use">
          {usable.map((model) => {
            const inUse = selectedModel?.id === model.id;
            return (
              <Row key={model.id} title={<>{model.name}{inUse && <Tag accent>In use</Tag>}</>} text={model.description}>
                {!inUse && <Btn onClick={() => onSelectModel(model)} disabled={isBusy}>Use</Btn>}
              </Row>
            );
          })}
        </Section>
      )}
      <Section title="Services" text="Your recording goes straight to the service you choose, which may charge you. Keys are stored encrypted on this computer.">
        {PROVIDERS.map((provider) => (
          <ProviderKey
            key={provider.id}
            provider={provider}
            saved={cloudProviders.find((p) => p.id === provider.id)}
            save={async (key, url, model) => {
              await saveCloudProvider(provider.id, key, url, model);
              await refreshCloudProviders();
            }}
            remove={async () => {
              await deleteCloudProvider(provider.id);
              await refreshCloudProviders();
            }}
            test={(key, url) => testCloudConnection(provider.id, key, url)}
          />
        ))}
      </Section>
    </>
  );
}
