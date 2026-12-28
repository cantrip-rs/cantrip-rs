use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// "Activate only if you have at least 7 life more than your starting life total" (CR 602.5, 103.4): asked as the ability is
/// activated.
fn seven_life_above_your_starting_life(q: &dyn Query, asker: &Asker) -> bool {
    statics::player_life_above_starting_life(q.state(), asker.controller) >= 7
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        tokens::create_a_white_flying_angel,
        "{T}: Create a 4/4 white Angel creature token with flying. Activate only if you have at least 7 life more than your starting life total and only as a sorcery.",
    )
    .sorcery_speed()
    .condition(seven_life_above_your_starting_life)],
    ..oracle::SPEAKER_OF_THE_HEAVENS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL];
