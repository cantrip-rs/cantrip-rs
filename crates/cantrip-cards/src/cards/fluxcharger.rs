use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

static QUESTION: Question = Question::new("Switch", "switch its power and toughness?", "", "Switch", "Leave it");

/// "Whenever you cast an instant or sorcery spell, you may switch this creature's power and toughness until end of turn." (CR 603.5,
/// 608.2d, 613.4d, 611.2a): the controller is asked as the ability resolves; if they accept, this creature's power and toughness are
/// switched, and each switch is its own, so two put the numbers back (CR 613.4d). Nothing is asked about one that has left the
/// battlefield: the switch is impossible then (CR 608.2d). Flying comes from the content JSON.
fn may_switch_this_power_and_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&QUESTION))? {
        effects::switch_power_toughness_this_turn(g, item.object, item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        may_switch_this_power_and_toughness,
        "Whenever you cast an instant or sorcery spell, you may switch this creature's power and toughness until end of turn.",
    )],
    ..oracle::FLUXCHARGER
};
