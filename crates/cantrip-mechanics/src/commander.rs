//! Commander recipes over the core designation and fixed identity queries (CR 903.3, 903.4).
use cantrip_api::*;

use crate::{choose, select};

/// Arcane Signet, Command Tower, Commander's Sphere and Path of Ancestry:
/// "Add one mana of any color in your commander's color identity." (CR 903.4f).
/// An empty identity still offers the ability, pays its cost and adds nothing (CR 106.5).
pub fn colors(q: &dyn Query, asker: &Asker) -> ColorSet {
    q.commander_color_identity(asker.controller).unwrap_or(ColorSet::NONE)
}

/// "Your commanders" and "a commander you own" (CR 903.3): the cards designated as commanders that `player` owns, whichever zone
/// they are in and whoever controls them. `Obj::became` leaves out the objects a commander was before it changed zones (CR 400.7),
/// its being in a zone at all the one it was in a game that was restarted (CR 728.1), which became nothing, and a phased-out one
/// is treated as though it does not exist (CR 702.26b). Tangleweave Armor and Visions of Duplicity ask the
/// greatest mana value among them, the latter of those on the battlefield or in the command zone alone.
pub fn owned_by(state: &GameState, player: PlayerId) -> impl Iterator<Item = ObjectId> + '_ {
    (0..state.objects.len() as u32).map(ObjectId).filter(move |&id| {
        let o = state.obj(id);
        o.commander && o.owner == player && o.became.is_none() && !o.zone.is(ZoneKind::Gone) && o.marks.phased.is_none()
    })
}

/// "A commander you own on the battlefield or in the command zone" (CR 903.3): `owned_by` in those two zones, whoever controls
/// one on the battlefield; a commander anywhere else counts for nothing. Stinging Study chooses among them.
pub fn on_battlefield_or_in_command_zone<'a>(q: &'a dyn Query, player: PlayerId) -> impl Iterator<Item = ObjectId> + 'a {
    owned_by(q.state(), player).filter(|&id| matches!(q.obj(id).zone.kind(), ZoneKind::Battlefield | ZoneKind::Command))
}

/// "The greatest mana value of a commander you own on the battlefield or in the command zone" (CR 903.3, 202.3): 0 without one.
/// Visions of Dread, Visions of Duplicity and Visions of Glory reduce their flashback costs by it, and Majestic Genesis reveals
/// that many cards.
pub fn greatest_mana_value_on_battlefield_or_in_command_zone(q: &dyn Query, player: PlayerId) -> u32 {
    on_battlefield_or_in_command_zone(q, player).map(|id| q.mana_value(id)).max().unwrap_or(0)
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

/// "If you control a commander" (CR 903.3d): a permanent on the battlefield that is a commander, under your control - whoever owns it (the
/// Fierce Guardianship and Will of the Mardu rulings). A commander in the command zone is no permanent, one phased out is treated as though
/// it doesn't exist (CR 702.26b), a copy of one is no commander (CR 903.3's example), and a merged permanent with a commander among its
/// components is one (CR 903.3c), as `Obj::commander` keeps it. Deflecting Swat, Fierce Guardianship, Deadly Rollick and Flawless Maneuver
/// ask it for their free cast; Biowaste Blob as its ability resolves; Akroma's Will, Jeska's Will, Collective Override and Will of the
/// Mardu as their modes are chosen (`ModalDef::up_to_if`, CR 601.2b, 700.2a).
pub fn you_control_a_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).commander)
}

/// "This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you own on the battlefield or in
/// the command zone" (CR 601.2f, 118.7, 903.3), as the change of one way of casting a card (`WayDef::cost_change`): whoever controls
/// it there; 0 without one, and a commander anywhere else counts for nothing. Visions of Dread, Visions of Duplicity and Visions of
/// Glory print it of their flashback.
pub fn less_by_your_greatest_commander(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(greatest_mana_value_on_battlefield_or_in_command_zone(q, player))
}

/// Eminence (an ability word, CR 207.2c): "if [this] is in the command zone or on the battlefield" (CR 603.4), the intervening "if" of
/// a triggered ability, asked as the event happens and again as the ability resolves, of the object it triggered from: one that has
/// changed zones since is a new object (CR 400.7), and the ability does nothing. The trigger itself functions in both zones
/// (`Trigger::functions_in`, CR 113.6b). Edgar Markov and Inalla, Archmage Ritualist print it.
pub fn in_the_command_zone_or_on_the_battlefield(q: &dyn Query, asker: &Asker) -> bool {
    let zone = q.obj(asker.source).zone;
    is_live(q, asker.source) && (zone.is(ZoneKind::Command) || zone.is(ZoneKind::Battlefield))
}

/// "Put your commander into your hand from the command zone." (CR 903.3, 408.3): only a commander card in the command zone that
/// this player owns. With two of them there the player chooses one as it happens (CR 608.2d), and with none it does nothing. A
/// commander cast from hand afterwards costs no commander tax (CR 903.8). Command Beacon's ability and Road of Return's second mode
/// print it.
pub fn return_your_commander_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let commanders: Vec<ObjectId> = g
        .state()
        .zone(Zone::COMMAND)
        .iter()
        .copied()
        .filter(|&id| g.obj(id).commander && g.obj(id).owner == you)
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::ReturnToHand, commanders, select::cards(select::exactly(1)))?;
    if let Some(&chosen) = chosen.first() {
        g.return_to_hand(&[chosen]);
    }
    Ok(())
}

/// "[This card] is the chosen color." (CR 604.3, 613.1e, layer 5), said after "If [this card] is your commander, choose a color before the
/// game begins" (`CardDef::chooses_commander_color`), to which it is linked (CR 607.2p): the color chosen for the commander it is, in every
/// zone. A card that is no commander, a copy of one among them, has no chosen color and stays the color it is. Clara Oswald,
/// Faceless One and The Prismatic Piper print it.
pub fn the_color_chosen_before_the_game(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(color) = view.state().commanders_chosen_color(view.linked_to(source)) {
        chars.colors = ColorSet::of(color);
    }
}

pub const MANA: AbilityDef = mana_ability(
    TAP,
    add_any_color(1),
    "{T}: Add one mana of any color in your commander's color identity.",
)
.colors_from(colors);

/// "For each time [a player has] cast a commander from the command zone this game" (CR 903.8): every cast by `player`, from the
/// command zone, of any commander, whoever owns it, a cast later countered included; a copy is not cast (CR 707.10). Jeska, Thrice Reborn
/// ("you") and Commander's Insight ("they") print it.
pub fn times_cast_a_commander_from_the_command_zone(q: &dyn Query, player: PlayerId) -> u32 {
    let commander = |spell: ObjectId| q.state().obj(spell).commander_id.is_some();
    q.history().all().iter().filter(|r| matches!(r.event, Event::Cast(c) if c.from == ZoneKind::Command && c.player == player && commander(c.spell))).count() as u32
}

/// "When you cast this spell, copy it for each time you've cast your commander from the command zone this game", with `NEW_TARGETS` "You
/// may choose new targets for the copies" (CR 707.10, 707.10c, 903.8): counted as the ability resolves, so a commander cast in response
/// counts, and one instruction to copy however many times. Fury Storm prints it with new targets; Empyrial Storm, Skull Storm and
/// Hatut Zeraze Strike Force without.
pub fn copy_this_spell_for_each_time_cast<const NEW_TARGETS: bool>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = times_cast_from_the_command_zone(&*g, item.controller);
    g.copy_spell_times(item.object, item.controller, NEW_TARGETS, times)?;
    Ok(())
}

/// "For each time you've cast your commander from the command zone this game" (CR 903.8): every cast by `player`, from the command
/// zone, of a commander they own, all of a player's commanders together, a cast later countered included (the rulings); a copy
/// is not cast (CR 707.10). Fury Storm prints it, as do the other Commander storms and Henzie "Toolbox" Torre.
pub fn times_cast_from_the_command_zone(q: &dyn Query, player: PlayerId) -> u32 {
    casts_of_your_commander(q.state(), q.history(), player)
}

/// `times_cast_from_the_command_zone`, read from the state and its history, so that a static ability counts it too
/// (`LayerQuery::history`): Vanguard of the Restless's +1/+1 for each.
pub fn casts_of_your_commander(state: &GameState, history: History<'_>, player: PlayerId) -> u32 {
    let theirs = |spell: ObjectId| state.obj(spell).commander_id.is_some() && state.obj(spell).owner == player;
    history.all().iter().filter(|r| matches!(r.event, Event::Cast(c) if c.from == ZoneKind::Command && c.player == player && theirs(c.spell))).count() as u32
}
