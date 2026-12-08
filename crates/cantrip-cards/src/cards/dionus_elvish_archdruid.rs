use cantrip_api::*;
use cantrip_mechanics::effects::{plus_one_counter_on_this, untap_self};
use cantrip_mechanics::{lands, statics};
use cantrip_mechanics::triggers::this_becomes_tapped;
use cantrip_oracle as oracle;

/// "Whenever this creature becomes tapped during your turn": by any path that taps it (CR 603.2e: not by entering tapped), while
/// the controller of the permanent that has the ability is the active player (CR 109.5: "your" is the controller of the object
/// the ability is on, the Elf's).
fn this_becomes_tapped_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if q.state().turn.active == me.controller { this_becomes_tapped(q, me.source, event) } else { None }
}

/// "Untap it and put a +1/+1 counter on it" (CR 701.26b, 122.1a): two instructions, each an event of its own, the counter going on
/// whether or not the untap did anything.
fn untap_it_and_put_a_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap_self(g, item)?;
    plus_one_counter_on_this(g, item)?;
    Ok(())
}

/// "Elves you control have '...'" (CR 613.1f), Elf read through Dionus's words (CR 612.2): the ability is the Elf's own, controlled
/// by its controller (CR 603.3a), and Dionus is an Elf, so it has it too. "This ability triggers only once each turn" counts each
/// instance on its own (CR 113.2c): a second Dionus's grant, or a new Dionus's, is another ability.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::TAPPED, this_becomes_tapped_during_your_turn),
        untap_it_and_put_a_counter_on_it,
        "Whenever this creature becomes tapped during your turn, untap it and put a +1/+1 counter on it. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Elf) }>,
        statics::grant_delayed_ability,
        "Elves you control have \"Whenever this creature becomes tapped during your turn, untap it and put a +1/+1 counter on it. This ability triggers only once each turn.\"",
    )],
    ..oracle::DIONUS_ELVISH_ARCHDRUID
};
