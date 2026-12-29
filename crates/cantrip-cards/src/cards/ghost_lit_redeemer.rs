use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), effects::gain_life_amount::<2>, "{W}, {T}: You gain 2 life."),
        ability(cost("{1}{W}").and(DISCARD_THIS), effects::gain_life_amount::<4>, "Channel \u{2014} {1}{W}, Discard this card: You gain 4 life.")
            .from(ZoneKind::Hand),
    ],
    ..oracle::GHOST_LIT_REDEEMER
};
