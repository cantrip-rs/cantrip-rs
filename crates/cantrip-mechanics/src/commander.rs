//! Commander recipes over the core designation and fixed identity queries (CR 903.3, 903.4).
use cantrip_api::*;

/// Arcane Signet, Command Tower, Commander's Sphere and Path of Ancestry:
/// "Add one mana of any color in your commander's color identity." (CR 903.4f).
/// An empty identity still offers the ability, pays its cost and adds nothing (CR 106.5).
pub fn colors(q: &dyn Query, asker: &Asker) -> ColorSet {
    q.commander_color_identity(asker.controller).unwrap_or(ColorSet::NONE)
}

/// "If you control your commander" (CR 903.3, 903.3d): a permanent on the battlefield, under your control, that is
/// your commander - a card designated as a commander that you own (the deck's commander is its owner's), or the
/// merged permanent one is part of (CR 903.3c, `Obj::commander`). Another player's commander you control does not
/// count, nor yours another player controls, nor a copy of a commander (CR 903.3's example); one of two commanders is
/// enough (the lieutenant rulings, 2018-07-13). The lieutenant cycle - Loyal Apprentice, Loyal Drake, Loyal Guardian,
/// Loyal Subordinate, Loyal Unicorn, Ironwill Forger, Siege-Gang Lieutenant - prints it as an intervening "if" (CR
/// 603.4), Fight for the Throne in a delayed trigger, T'Chaka, Venerable King as an activation restriction.
pub fn you_control_your_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).commander && q.obj(id).owner == asker.controller)
}

/// "If you control a commander" (CR 903.3d): a permanent on the battlefield that is a commander, under your control -
/// whoever owns it (the Fierce Guardianship and Will of the Mardu rulings). A commander in the command zone is no
/// permanent, one phased out is treated as though it doesn't exist (CR 702.26b), a copy of one is no
/// commander (CR 903.3's example), and a merged permanent with a commander among its components is one (CR 903.3c), as
/// `Obj::commander` keeps it. Deflecting Swat, Fierce Guardianship, Deadly Rollick and Flawless Maneuver ask it for
/// their free cast; Akroma's Will, Jeska's Will, Collective Override and Will of the Mardu as their modes are chosen
/// (`ModalDef::up_to_if`, CR 601.2b, 700.2a).
pub fn you_control_a_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).commander)
}

pub const MANA: AbilityDef = mana_ability(
    TAP,
    add_any_color(1),
    "{T}: Add one mana of any color in your commander's color identity.",
)
.colors_from(colors);
