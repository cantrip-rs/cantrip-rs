use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}"),
        effects::return_this_card_with_counters::<{ CounterKind::PlusOne as usize }, 2, true>,
        "{3}{B}: Return this card from your graveyard to the battlefield tapped with two +1/+1 counters on it.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::RETROFITTED_TRANSMOGRANT
};
