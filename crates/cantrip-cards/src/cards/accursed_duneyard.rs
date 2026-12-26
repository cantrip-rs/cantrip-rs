use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

/// "Target Shade, Skeleton, Specter, Spirit, Vampire, Wraith, or Zombie" (CR 115.1, 205.3m): a permanent on the battlefield, of any
/// controller, that has one of those creature types as the layers make it.
fn shade_skeleton_specter_spirit_vampire_wraith_or_zombie(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(
        q,
        asker,
        t,
        &[Subtype::Shade, Subtype::Skeleton, Subtype::Specter, Subtype::Spirit, Subtype::Vampire, Subtype::Wraith, Subtype::Zombie],
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}").and(TAP), regenerate::target_effect, "{2}, {T}: Regenerate target Shade, Skeleton, Specter, Spirit, Vampire, Wraith, or Zombie.")
            .targets(&[target(shade_skeleton_specter_spirit_vampire_wraith_or_zombie)]),
    ],
    ..oracle::ACCURSED_DUNEYARD
};
