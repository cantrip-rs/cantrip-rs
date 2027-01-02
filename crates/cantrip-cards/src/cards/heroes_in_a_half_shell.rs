use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever one or more Mutants, Ninjas, and/or Turtles you control deal combat damage to a player" (CR 510.2, 603.2c): each of them is
/// a member of the batch for the player it damaged (the player in `data[1]`, `batch_by_data`), so the ability triggers once for each
/// player damaged, with those that dealt it as the batch's objects. The three words are read through this card's text (CR 612.2).
fn mutant_ninja_or_turtle_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, target: Target::Player(player), amount, kind, .. } = event else { return None };
    if !kind.is_combat() || *amount == 0 || q.controller(*from) != me.controller {
        return None;
    }
    let (words, chars) = (q.words(me.source), q.chars(*from));
    let named = [Subtype::Mutant, Subtype::Ninja, Subtype::Turtle].into_iter().any(|kind| chars.has_subtype(words.subtype(kind)));
    named.then_some(Fired { subject: Target::Object(*from), data: [0, player.0 as u32] })
}

/// "Put a +1/+1 counter on each of those creatures and draw a card" (CR 608.2, 122.1): the counters all at once, then the card.
fn counter_on_each_of_them_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let them = g.event_objects(item).to_vec();
    effects::counters_on_each(g, &them, CounterKind::PlusOne, 1);
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, mutant_ninja_or_turtle_deals_combat_damage_to_player),
        counter_on_each_of_them_and_draw,
        "Whenever one or more Mutants, Ninjas, and/or Turtles you control deal combat damage to a player, put a +1/+1 counter on each of those creatures and draw a card.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::HEROES_IN_A_HALF_SHELL
};
