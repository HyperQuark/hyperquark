import { renderer, target_skins } from "../shared";

export function gotofrontback(target_index: number, frontback: number) {
  try {
    renderer().setDrawableOrder(
      target_skins()[target_index][1],
      Infinity * frontback,
      "sprite",
    );
  } catch (e) {
    throw Object.assign(e, {
      cause: `target index was ${target_index}, target_skins has length ${target_skins().length}`,
    });
  }
}
