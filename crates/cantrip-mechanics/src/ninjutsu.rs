//! Ninjutsu (CR 702.49), the ability of a card in hand that swaps it for an unblocked attacker, and commander ninjutsu, the
//! variant that also functions from the command zone (CR 702.49d).

use cantrip_api::*;

use crate::combat::unblocked_attacker_you_control;

/// "Put this card onto the battlefield from your hand [or the command zone] tapped and attacking": attacking what the
/// returned creature was (the cost left that in the ability's `subject`), without having been declared as an attacker
/// (CR 508.4). The card is put there from the zone the ability was activated from: a card that has left it since is a new
/// object (CR 400.7), and the ability does nothing - ninjutsu's hand, or commander ninjutsu's hand or command zone.
fn put_onto_battlefield_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zone = g.obj(item.object).zone;
    if !cantrip_api::is_live(g, item.object) || !(zone.is(ZoneKind::Hand) || zone.is(ZoneKind::Command)) {
        return Ok(());
    }
    if item.subject == Target::None {
        g.put_onto_battlefield(item.object, item.controller, true)?;
    } else {
        g.put_onto_battlefield_attacking(item.object, item.controller, item.subject, &[])?;
    }
    Ok(())
}

/// Ninjutsu `cost` (CR 702.49a): "{cost}, Return an unblocked attacker you control to its owner's hand: Put this card
/// onto the battlefield from your hand tapped and attacking." Kaito, Bane of Nightmares and Fallen Shinobi print it;
/// `text` is the ability's full text, which a scenario's `Ability:` matches. It is one of the class "ninjutsu abilities"
/// (`ActivatedDef::ninjutsu`), as commander ninjutsu is.
pub const fn ninjutsu(cost: ManaCost, text: &'static str) -> AbilityDef {
    ability(Cost::mana(cost).and(return_to_hand(1, unblocked_attacker_you_control)), put_onto_battlefield_attacking, text)
        .from(ZoneKind::Hand)
        .ninjutsu()
}

/// Commander ninjutsu `cost` (CR 702.49d): ninjutsu that also functions while the card is in the command zone - "{cost},
/// Return an unblocked attacker you control to its owner's hand: Put this card onto the battlefield from your hand or the
/// command zone tapped and attacking." Yuriko, the Tiger's Shadow prints it. Its owner activates it there (CR 602.2); it is
/// no cast, so no commander tax is paid for it and it adds none to a later cast (CR 903.8). One of the class "ninjutsu
/// abilities" (`ActivatedDef::ninjutsu`); `text` is the ability's full text, as for `ninjutsu`.
pub const fn commander_ninjutsu(cost: ManaCost, text: &'static str) -> AbilityDef {
    ninjutsu(cost, text).also_from(ZoneKind::Command)
}
