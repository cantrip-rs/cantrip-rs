use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, targets};
use cantrip_oracle as oracle;

/// "Target Zombie card from your graveyard": any card with the type, a kindred card that is no creature card too (CR 308.2).
fn zombie_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Zombie])
}

/// "Destroy target non-Zombie creature. It can't be regenerated. Return up to one target Zombie card from your graveyard to your
/// hand" (CR 701.19c, 400.7): each target is checked as the spell resolves (CR 608.2b), so a Zombie card is returned even if the
/// creature is gone, and the creature is destroyed even if the card is gone.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target_no_regen(g, item, 0);
    if let Some(card) = targets::object(g, item, 1) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NON_ZOMBIE_CREATURE, target(zombie_card_in_your_graveyard).optional()], effect),
    ..oracle::CRUEL_REVIVAL
};
