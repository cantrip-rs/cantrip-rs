//! "The greatest power among creatures you control" (CR 208.1): Ghalta the Unstoppable, Go Ninja Go, Repulsive Mutation,
//! Tyvar, the Pummeler, The Great Henge and Rise of the Deathbringer ask it; Triumphant Chomp and Return of the Wildspeaker
//! ask it of the creatures a filter keeps.

use cantrip_api::*;

/// The greatest power among the creatures `player` controls, as the characteristics are now (CR 208.1), signed. A creature
/// has a power, so a creature whose power is not a number is not one to count; with no creature the value is 0. A negative
/// greatest power is returned as it is: an effect that sets a token's power and toughness to it (Tumbleweed Rising's X/X
/// Elemental) makes a token of that size (CR 107.1b's exception, CR 111.3; owner's ruling, #3716). A caller that uses it as
/// an amount - cards to draw, damage, life, mana, counters, a cost, +X/+X - counts a negative one as 0 itself, at the use
/// (CR 107.1b).
pub fn among_creatures_you_control(q: &dyn Query, player: PlayerId) -> i32 {
    among_creatures_you_control_where(q, player, |_| true)
}

/// The greatest power among the creatures `player` controls that `keep` keeps, read from their characteristics as they are
/// now (CR 208.1), as `among_creatures_you_control` reads them: only a creature has a power (CR 208.3), one whose power is
/// not a number is not counted, with none kept the value is 0, and a negative one is returned as it is - its caller floors
/// it where it is an amount (CR 107.1b). Triumphant Chomp (its Dinosaurs) and Return of the Wildspeaker (its non-Human
/// creatures) ask it.
pub fn among_creatures_you_control_where(q: &dyn Query, player: PlayerId, keep: impl Fn(&Chars) -> bool) -> i32 {
    q.permanents_of(player)
        .into_iter()
        .map(|id| q.chars(id))
        .filter(|c| c.is(CardType::Creature) && keep(c))
        .filter_map(|c| c.power)
        .max()
        .unwrap_or(0)
}

/// The greatest toughness among the creatures `player` controls other than `except` (CR 208.1), read as the characteristics
/// are now (CR 608.2h): a creature that has left the battlefield is not one of them. With none, or none with a toughness, the
/// value is 0; a negative one is returned as it is, and its caller floors it where it is an amount (CR 107.1b). Arbor Adherent's
/// mana, Flourishing Hunter's life and Bighorner Rancher's ask it, each with itself as `except`.
pub fn greatest_toughness_among_other_creatures_you_control(q: &dyn Query, player: PlayerId, except: ObjectId) -> i32 {
    q.permanents_of(player)
        .into_iter()
        .filter(|&id| id != except)
        .map(|id| q.chars(id))
        .filter(|c| c.is(CardType::Creature))
        .filter_map(|c| c.toughness)
        .max()
        .unwrap_or(0)
}

/// Whether `player` controls a creature with the greatest power among all creatures on the battlefield, or tied for it (CR
/// 208.1), read as the characteristics are now: every creature counts, the player's own included. With no creature on the
/// battlefield there is none to control, so the answer is no. Summon Fenrir's Ecliptic Growl, Thickest in the Thicket's end
/// step and Triumph of Ferocity's upkeep ask it.
pub fn controls_a_greatest_power_creature(q: &dyn Query, player: PlayerId) -> bool {
    let creatures: Vec<(ObjectId, i32)> = q
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| q.chars(id).is(CardType::Creature))
        .map(|id| (id, q.chars(id).power.unwrap_or(0)))
        .collect();
    let Some(greatest) = creatures.iter().map(|&(_, power)| power).max() else { return false };
    creatures.iter().any(|&(id, power)| power == greatest && q.controller(id) == player)
}

/// "Draw a card if you control a creature with the greatest power among creatures on the battlefield" (CR 208.1, 608.2c):
/// the condition is judged as the ability resolves, a tie counting, and `n` cards are drawn when it holds. Primal Empathy's
/// and Triumph of Ferocity's upkeep, High Score's end step and Summon Fenrir's Ecliptic Growl print it; Thickest in the
/// Thicket draws two.
pub fn draw_if_you_control_a_greatest_power_creature(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    if controls_a_greatest_power_creature(g, item.controller) {
        return crate::effects::draw(g, item, n);
    }
    Ok(())
}

/// "Each of `players` sacrifices a creature with the greatest power among creatures they control" (CR 701.21a, 208.1, 101.4):
/// in the order given, each player still in the game picks one of their creatures tied for the greatest power as it is now (a
/// creature that left the battlefield reads its last known power), and all the picks are sacrificed together as one action.
/// What was sacrificed is returned, as `sacrifice_chosen` returns it: nothing where the greatest can't be sacrificed (CR 101.2).
/// Gix's Command (each opponent) and Consumed by Greed (target opponent) ask it; Consume reads the sacrificed creature's power.
pub fn sacrifice_one_with_the_greatest_power(g: &mut dyn Game, source: ObjectId, players: &[PlayerId]) -> Result<LeftBattlefield, Suspend> {
    let doomed = each_picks_one_with_the_greatest_power(g, source, players, Purpose::Sacrifice)?;
    Ok(g.sacrifice_each(&doomed))
}

/// Each of `players`, in the order given, picks one of the creatures they control tied for the greatest power among creatures they
/// control (CR 208.1, 101.4), each knowing the picks before theirs (CR 101.4b); a creature that has left reads its last known
/// power, and a player with no creature picks nothing. The picks, for the caller to act on all at once: what is sacrificed by
/// `sacrifice_one_with_the_greatest_power`, what Olórin's Searing Light exiles.
pub fn each_picks_one_with_the_greatest_power(g: &mut dyn Game, source: ObjectId, players: &[PlayerId], purpose: Purpose) -> Result<Vec<(PlayerId, ObjectId)>, Suspend> {
    let mut picks: Vec<(PlayerId, ObjectId)> = Vec::new();
    crate::players::each_in_turn(g, players, |g, who| {
        let mine: Vec<(ObjectId, i32)> = g
            .permanents_of(who)
            .into_iter()
            .filter(|&id| g.chars(id).is(CardType::Creature))
            .map(|id| (id, crate::targets::power_or_last_known(g, id)))
            .collect();
        let Some(greatest) = mine.iter().map(|&(_, p)| p).max() else { return Ok(()) };
        let eligible: Vec<ObjectId> = mine.iter().filter(|&&(_, p)| p == greatest).map(|&(id, _)| id).collect();
        let picked = crate::choose::select(g, who, source, purpose, eligible, crate::select::Selection::new(crate::select::Count::Exactly(1)))?;
        if let Some(&card) = picked.first() {
            picks.push((who, card));
        }
        Ok(())
    })?;
    Ok(picks)
}

/// "Creatures you control gain trample and get +X/+X until end of turn, where X is the greatest power among creatures you
/// control" as a spell's or ability's whole effect. The creatures are the ones on the battlefield as it resolves and no creature
/// that enters later (CR 611.2c); X is worked out once, then (CR 608.2h); a negative greatest power gives +0/+0 (CR 107.1b).
/// Overwhelming Stampede and Pathbreaker Ibex print it.
pub fn creatures_you_control_gain_trample_and_get_plus_the_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = among_creatures_you_control(g, item.controller).max(0);
    crate::effects::pump_and_trample_creatures_you_control(g, item, x, x);
    Ok(())
}
