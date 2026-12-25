use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}")),
    abilities: &[triggered(
        THIS_ENTERS,
        effects::other_creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
        "When this creature enters, if it was kicked, other creatures you control gain deathtouch until end of turn.",
    )
    .condition(was_kicked)],
    ..oracle::BLOOD_SPORT_CHAMPION
};
