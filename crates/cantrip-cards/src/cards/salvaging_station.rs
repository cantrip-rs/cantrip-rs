use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target noncreature artifact card with mana value 1 or less from your graveyard" (CR 115.1, 202.3): a card from your
/// graveyard that is an artifact and not a creature, its mana value at most 1 (an X in its cost counts as 0, CR 202.3e).
fn noncreature_artifact_card_with_mana_value_1_or_less_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &[CardType::Artifact], 1)
        && matches!(t, Target::Object(id) if !q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::return_first_target_to_battlefield, "{T}: Return target noncreature artifact card with mana value 1 or less from your graveyard to the battlefield.")
            .targets(&[target(noncreature_artifact_card_with_mana_value_1_or_less_in_your_graveyard)]),
        triggered(triggers::CREATURE_DIES, effects::may_untap_self, "Whenever a creature dies, you may untap this artifact."),
    ],
    ..oracle::SALVAGING_STATION
};
