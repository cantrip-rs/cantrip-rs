use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "It deals X damage to each creature with flying": X is the value announced as the channel ability was put on the stack
/// (CR 107.3); the creatures are the ones on the battlefield as it resolves, all dealt together (CR 120.3).
fn x_damage_to_each_creature_with_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_with_flying(g, item, item.x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{X}{G}").and(TAP),
            effects::damage_first_target_x,
            "{X}{G}, {T}: Arashi deals X damage to target creature with flying.",
        )
        .targets(&[targets::CREATURE_WITH_FLYING]),
        ability(
            cost("{X}{G}{G}").and(DISCARD_THIS),
            x_damage_to_each_creature_with_flying,
            "Channel \u{2014} {X}{G}{G}, Discard this card: It deals X damage to each creature with flying.",
        )
        .from(ZoneKind::Hand),
    ],
    ..oracle::ARASHI_THE_SKY_ASUNDER
};
