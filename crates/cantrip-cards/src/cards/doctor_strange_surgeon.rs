use cantrip_api::*;
use cantrip_mechanics::replacements::GAIN_TWICE_THAT_MUCH_LIFE;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "If you have at least 10 life more than your starting life total" (CR 119.1): the intervening-if of the combat trigger, read for
/// this card's controller when the trigger is checked and again when it resolves.
fn ten_life_above_starting_life(q: &dyn Query, asker: &Asker) -> bool {
    statics::player_life_above_starting_life(q.state(), asker.controller) >= 10
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_BEGINNING_OF_COMBAT,
        effects::creatures_you_control_get_and_gain::<2, 2, { Keywords::of(&[Keyword::Vigilance]).0 }>,
        "At the beginning of each combat, if you have at least 10 life more than your starting life total, creatures you control get +2/+2 and gain vigilance until end of turn.",
    )
    .condition(ten_life_above_starting_life)],
    replacements: &[GAIN_TWICE_THAT_MUCH_LIFE],
    ..oracle::DOCTOR_STRANGE_SURGEON
};
