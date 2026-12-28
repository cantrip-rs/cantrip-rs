use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const EXILE: Question = Question::new("Exile", "exile the targeted creatures and creature cards?", "They return to their owners' hands when this leaves the battlefield", "Exile them", "Don't exile");

/// "Other target creatures from the battlefield and/or creature cards from graveyards" (CR 115.1): "other"
/// is said of the creatures on the battlefield alone (the ruling), so her own card in a graveyard may be a target.
fn other_creature_or_creature_card_in_a_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_creature_filter(q, asker, t) || targets::card_in_graveyard(q, t, &[CardType::Creature])
}

/// "You may exile up to three other target creatures from the battlefield and/or creature cards from graveyards." (CR 607.2a,
/// 608.2b): the "may" is asked as it resolves; the targets still legal are exiled together and remembered as exiled with this
/// creature. Should it have left already, its leaves ability found nothing and they stay exiled (the ruling).
fn may_exile_the_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = targets::legal_objects(g, item);
    if !chosen.is_empty() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE))? {
        g.exile_with(&chosen, g.linked(item), false);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_exile_the_targets,
            "When this creature enters, you may exile up to three other target creatures from the battlefield and/or creature cards from graveyards.",
        )
        .targets(&[target(other_creature_or_creature_card_in_a_graveyard).between(0, 3)]),
        triggered(
            triggers::THIS_LEAVES,
            effects::return_exiled_to_hand,
            "When this creature leaves the battlefield, return the exiled cards to their owners' hands.",
        ),
    ],
    ..oracle::ANGEL_OF_SERENITY
};
