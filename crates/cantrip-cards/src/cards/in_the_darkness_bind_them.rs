use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{haste_until_end_of_turn, the_ring, tokens};
use cantrip_oracle as oracle;

/// I, II, III: "Create a 3/3 black Wraith creature token with menace. The Ring tempts you." (CR 111.1, 701.54a): two sentences,
/// so the token is on the battlefield when the Ring-bearer is chosen (it may be the Wraith).
fn wraith_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WRAITH_3_3_BLACK_MENACE, 1)?;
    the_ring::the_ring_tempts_you(g, item)
}

/// The slot for one opponent of "for each opponent, gain control of up to one target creature that player controls" (CR 601.2c,
/// 115.1): a creature that opponent controls.
fn creature_the_slots_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    targets::controlled_by_slot_opponent(q, id) && filters::creature(q, asker, id)
}

const FOR_EACH_OPPONENT: TargetSpec =
    target(creature_the_slots_opponent_controls).between(0, TargetSpec::EACH_OPPONENT).labelled("Creature {player} controls");

/// IV: "For each opponent, gain control of up to one target creature that player controls until end of turn. Untap those
/// creatures. They gain haste until end of turn. The Ring tempts you." (CR 613.1b, 611.2a, 608.2b, 701.54a): each target still
/// legal is taken, all at once, untapped together, given haste, and then the Ring tempts you - even with no creature taken, when
/// no target was chosen (an ability whose chosen targets are all illegal does not resolve at all, CR 608.2b).
fn take_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.gain_control_of_all(item.object, &creatures, item.controller, Duration::EndOfTurn);
    // The control and the haste are two sentences' effects (CR 608.2c, 613.6), and untapping creatures already untapped
    // makes no event between them.
    g.end_sentence();
    g.untap_together(&creatures);
    instruction(g, |g| {
        for &creature in &creatures {
            haste_until_end_of_turn(g, item.object, creature);
        }
    });
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, wraith_then_the_ring_tempts_you, "I, II, III \u{2014} Create a 3/3 black Wraith creature token with menace. The Ring tempts you."),
        chapter(2, wraith_then_the_ring_tempts_you, "I, II, III \u{2014} Create a 3/3 black Wraith creature token with menace. The Ring tempts you."),
        chapter(3, wraith_then_the_ring_tempts_you, "I, II, III \u{2014} Create a 3/3 black Wraith creature token with menace. The Ring tempts you."),
        chapter(
            4,
            take_them,
            "IV \u{2014} For each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures. They gain haste until end of turn. The Ring tempts you.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
    ],
    ..oracle::IN_THE_DARKNESS_BIND_THEM
};

pub static EXTRA: &[&CardDef] = &[&tokens::WRAITH_3_3_BLACK_MENACE];
