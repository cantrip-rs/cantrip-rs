use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{effects, eternalize, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "GetPlusXPower",
    "have the targeted creature get +X/+X until end of turn, where X is this creature's power?",
    "Chosen as the ability resolves",
    "Get +X/+X",
    "Don't",
);

/// "When this creature enters, you may have target creature get +X/+X until end of turn, where X is this creature's power" (CR 603.1,
/// 603.5, 611.2a, 608.2h): the target is mandatory and chosen as the trigger goes on the stack; the ability goes on the stack whether
/// or not the player intends the option, and the "may" is asked as it resolves. Only if the player accepts is X worked out and the pump
/// applied. If the target is no longer legal the ability does not resolve, so nothing is asked (CR 608.2b).
fn may_have_target_creature_get_plus_x_x_for_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::target_creature_gets_plus_x_x_for_this_power(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_have_target_creature_get_plus_x_x_for_its_power,
            "When this creature enters, you may have target creature get +X/+X until end of turn, where X is this creature's power.",
        )
        .targets(&[targets::CREATURE]),
        eternalize::ability(
            mana("{4}{G}{G}"),
            "Eternalize {4}{G}{G} ({4}{G}{G}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Jackal Wizard with no mana cost. Eternalize only as a sorcery.)",
        ),
    ],
    ..oracle::RESILIENT_KHENRA
};
