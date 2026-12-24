use cantrip_api::*;
use cantrip_mechanics::{double, fight, targets};
use cantrip_oracle as oracle;

/// "Choose one or both" (CR 700.2): the modes are carried out in the order printed (CR 608.2c), so with both, a creature that is
/// doubled and then fights deals damage by its doubled power.
static MODAL: ModalDef = modes(&[
    mode(double::target_creatures_power_and_toughness, "Double target creature's power and toughness until end of turn.").targets(&[targets::CREATURE]),
    mode(fight::first_target_fights_second, "Target creature you control fights target creature an opponent controls.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::EPIC_FIGHT };
