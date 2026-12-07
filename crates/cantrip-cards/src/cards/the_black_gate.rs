use cantrip_api::*;
use cantrip_mechanics::{choose, mana, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature can't be blocked by creatures that player controls" (CR 509.1b): the restriction on the creature `on`, as an
/// attacker, that no creature controlled by the seat `SEAT` may block it, read from each blocker's controller as blockers are
/// declared - so creatures that player gains control of, or that enter, later this turn are under it too (the rulings).
fn not_blocked_by_creatures_of<const SEAT: u8>(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || q.controller(blocker) != PlayerId(SEAT)
}

const fn rule<const SEAT: u8>(text: &'static str) -> LastingBlockRule {
    LastingBlockRule { text, allows: not_blocked_by_creatures_of::<SEAT> }
}

/// One rule for each seat a game deals (`MAX_SEATS`), in seat order: the effect's `index` is the seat of the player chosen.
static BLOCK_RULES: [LastingBlockRule; 8] = [
    rule::<0>("Can't be blocked by creatures that player 1 controls"),
    rule::<1>("Can't be blocked by creatures that player 2 controls"),
    rule::<2>("Can't be blocked by creatures that player 3 controls"),
    rule::<3>("Can't be blocked by creatures that player 4 controls"),
    rule::<4>("Can't be blocked by creatures that player 5 controls"),
    rule::<5>("Can't be blocked by creatures that player 6 controls"),
    rule::<6>("Can't be blocked by creatures that player 7 controls"),
    rule::<7>("Can't be blocked by creatures that player 8 controls"),
];

/// "Choose a player with the most life or tied for most life. Target creature can't be blocked by creatures that player controls
/// this turn." The player is chosen as the ability resolves (CR 608.2d, 702.105a), by its controller and not targeted, before
/// anything is done; only their life as it resolves matters (the rulings). The restriction is a continuous effect of the
/// resolving ability on the target (CR 611.2a); a target that has left the battlefield is left alone (CR 608.2b).
fn cant_be_blocked_by_the_leader(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let candidates: Vec<PlayerId> = g.state().apnap().filter(|&p| triggers::has_most_life(g, p)).collect();
    // The question names the creature the restriction is for; an ability whose one target is illegal does not resolve at all
    // (CR 608.2b), so there is no question to ask without it.
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let Some(chosen) = choose::player_about(g, item.controller, item.object, candidates, "CantBlock", creature)? else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::BlockRestriction { card: item.ability.card, index: chosen.0 }, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(
            cost("{1}{B}").and(TAP),
            cant_be_blocked_by_the_leader,
            "{1}{B}, {T}: Choose a player with the most life or tied for most life. Target creature can't be blocked by creatures that player controls this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    lasting_block_rules: &BLOCK_RULES,
    ..oracle::THE_BLACK_GATE
};
