use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Vampire or Wizard creature card from your graveyard" (CR 115.1, 205.3m): a creature card that is either, both
/// words read through this card's text (CR 612.2).
fn vampire_or_wizard_creature_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Vampire, Subtype::Wizard])
}

/// Lifelink is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::may_return_first_target_to_battlefield, "When this creature enters, you may return target Vampire or Wizard creature card from your graveyard to the battlefield.")
        .targets(&[target(vampire_or_wizard_creature_card)])],
    ..oracle::BLOODLINE_NECROMANCER
};
