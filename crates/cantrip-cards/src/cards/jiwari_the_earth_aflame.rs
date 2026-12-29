use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Channel: "It deals X damage to each creature without flying" (CR 107.3, 120.3). The card discarded as the cost is the source,
/// and X is the number announced.
fn x_damage_to_each_creature_without_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_without_flying_n(g, item, item.x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{X}{R}").and(TAP), effects::damage_first_target_x, "{X}{R}, {T}: Jiwari deals X damage to target creature without flying.")
            .targets(&[targets::CREATURE_WITHOUT_FLYING]),
        ability(
            cost("{X}{R}{R}{R}").and(DISCARD_THIS),
            x_damage_to_each_creature_without_flying,
            "Channel — {X}{R}{R}{R}, Discard this card: It deals X damage to each creature without flying.",
        )
        .from(ZoneKind::Hand),
    ],
    ..oracle::JIWARI_THE_EARTH_AFLAME
};
