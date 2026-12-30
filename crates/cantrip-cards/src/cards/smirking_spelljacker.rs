use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target spell an opponent controls" (CR 115.1, 112.1): any spell on the stack another player controls.
fn spell_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

/// "You may cast the exiled card without paying its mana cost." (CR 607.3, 608.2g, 118.9): each of them if this creature has exiled more
/// than one. A card not cast stays exiled.
fn may_cast_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    choose::cast_any_number_free(g, item.controller, item.object, &cards)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::exile_first_target_spell_with_this, "When this creature enters, exile target spell an opponent controls.")
            .targets(&[target(spell_an_opponent_controls)]),
        triggered(
            triggers::THIS_ATTACKS,
            may_cast_the_exiled_card,
            "Whenever this creature attacks, if a card is exiled with it, you may cast the exiled card without paying its mana cost.",
        )
        .condition(|q, asker| !q.exiled_with(q.linked_to(asker)).is_empty()),
    ],
    ..oracle::SMIRKING_SPELLJACKER
};
