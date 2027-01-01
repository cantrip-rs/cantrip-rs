use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you don't control dies" (CR 700.4, 603.10a), about that creature, from which "it" finds the card it became
/// (CR 400.7e).
fn creature_you_dont_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::creature_an_opponent_controls_dies(q, me, event)?;
    Fired::about(Target::Object(*old))
}

/// "That creature is a black Zombie in addition to its other colors and types" (CR 105.3, 205.1b, 611.2e): what it enters as,
/// both words read through the text (CR 612.2), for as long as it stays the object it is.
static AS_A_BLACK_ZOMBIE_TOO: EntersAs = EntersAs { subtypes: &[Subtype::Zombie], adds_colors: ColorSet::of(Color::Black), ..EntersAs::NONE };

/// "Return it to the battlefield under your control with an additional +1/+1 counter on it" (CR 603.7c, 122.6): the card, if it is
/// still in the graveyard it went to (CR 400.7).
fn return_it_as_a_black_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = g.event_objects(item).iter().copied().filter(|&card| is_live(g, card)).map(|card| (card, item.controller)).collect();
    g.put_all_onto_battlefield_becoming(&cards, item, &AS_A_BLACK_ZOMBIE_TOO, &[(CounterKind::PlusOne, 1)])?;
    Ok(())
}

const RETURN: &str = "Return it to the battlefield under your control with an additional +1/+1 counter on it at the beginning of the next end step.";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_you_dont_control_dies),
        delayed::at_next_end_step_about_what_it_became::<0>,
        "Whenever a creature you don't control dies, return it to the battlefield under your control with an additional +1/+1 counter on it at the beginning of the next end step. That creature is a black Zombie in addition to its other colors and types.",
    )],
    delayed: &[delayed_trigger(return_it_as_a_black_zombie, RETURN)],
    ..oracle::GRAVE_BETRAYAL
};
