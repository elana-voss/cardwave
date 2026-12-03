// Shared by the logic tests: values of the API's types that several tests build, so a change of a type is one edit here.
import type { Kind } from "./api/generated/Kind";
import type { PickedView } from "./api/generated/PickedView";
import type { ThinkingSwitch } from "./api/generated/ThinkingSwitch";

/** A kind's pick as the server tells it, its model's thinking a switch in `state`. */
export const picked = (kind: Kind, provider_id: number, model: string, state: ThinkingSwitch = "on"): PickedView => ({
  kind,
  provider_id,
  model,
  thinking: { control: "switch", state },
  gone: false,
});
