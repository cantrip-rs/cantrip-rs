use cantrip_api::*;
use cantrip_mechanics::{effects, raid, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    abilities: &[ability(
        cost("{3}{R}{R}"),
        effects::return_this_to_hand,
        "Raid \u{2014} {3}{R}{R}: Return this card from your graveyard to your hand. Activate only if you attacked this turn.",
    )
    .from(ZoneKind::Graveyard)
    .condition(raid::you_attacked_this_turn)],
    ..oracle::REPEATING_BARRAGE
};
