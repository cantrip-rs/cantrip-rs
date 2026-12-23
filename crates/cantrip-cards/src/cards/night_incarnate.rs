use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{3}{B}")), "Evoke {3}{B}")],
    abilities: &[
        evoke::sacrifice_trigger("When Night Incarnate enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_LEAVES, effects::all_creatures_get::<-3, -3>, "When this creature leaves the battlefield, all creatures get -3/-3 until end of turn."),
    ],
    ..oracle::NIGHT_INCARNATE
};
