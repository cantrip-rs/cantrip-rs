use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::target_creature_gets::<-3, -3>,
        "Hellbent \u{2014} When this creature dies, if you have no cards in hand, target creature gets -3/-3 until end of turn.",
    )
    .targets(&[targets::CREATURE])
    .condition(you_have_no_cards_in_hand)],
    ..oracle::SLAUGHTERHOUSE_BOUNCER
};
