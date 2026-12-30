use cantrip_api::*;
use cantrip_mechanics::{effects, outlaw, targets};
use cantrip_oracle as oracle;

/// "Outlaw creature card [in] your graveyard" (CR 700.12): a creature card that is an Assassin, Mercenary, Pirate, Rogue or Warlock.
fn outlaw_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if outlaw::is_outlaw(&q.chars(id)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(outlaw_creature_card_in_your_graveyard).counted()], effects::return_targets_to_battlefield),
    ..oracle::BACK_IN_TOWN
};
