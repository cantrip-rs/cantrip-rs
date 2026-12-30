use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring, triggers, vote};
use cantrip_oracle as oracle;

/// "If another Elf entered the battlefield under your control this turn" (CR 603.4, 603.6a): the intervening "if" of the trigger,
/// asked as it would trigger and again as it resolves. Each Elf is judged as it entered (its controller and subtypes then),
/// whatever has happened to it since (CR 608.2h), any permanent that is an Elf, and Galadriel herself does not count.
fn another_elf_entered_under_your_control_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let elf = q.words(asker.source).subtype(Subtype::Elf);
    q.history()
        .entered()
        .any(|e| e.permanent != asker.source && e.controller == asker.controller && e.chars(q).has_subtype(elf))
}

/// Will of the council (CR 701.38a): starting with you, each player votes for dominion or guidance. If dominion gets more votes,
/// the Ring tempts you (CR 701.54a), then you put a +1/+1 counter on your Ring-bearer. If guidance gets more votes or the vote is
/// tied, draw a card.
fn will_of_the_council(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if vote::first_option_wins(g, item, &CARD)? {
        the_ring::tempts(g, item.controller, item.object)?;
        g.end_sentence();
        if let Some(bearer) = g.ring_bearer(item.controller) {
            g.add_counters(bearer, CounterKind::PlusOne, 1);
        }
    } else {
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        will_of_the_council,
        "Will of the council \u{2014} At the beginning of combat on your turn, if another Elf entered the battlefield under your control this turn, starting with you, each player votes for dominion or guidance. If dominion gets more votes, the Ring tempts you, then you put a +1/+1 counter on your Ring-bearer. If guidance gets more votes or the vote is tied, draw a card.",
    )
    .condition(another_elf_entered_under_your_control_this_turn)],
    labels: &["dominion", "guidance"],
    ..oracle::GALADRIEL_ELVEN_QUEEN
};
