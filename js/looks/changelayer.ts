import { renderer, target_skins } from "../shared";

export function changelayer(target_index: number, layerChange: number) {
  renderer().setDrawableOrder(
    target_skins()[target_index][1],
    layerChange,
    "sprite",
    true,
  );
  console.log(`moving target ${target_index}'s layer by ${layerChange}`);
}
