use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever one or more creatures you control with flying deal combat damage to a player" (CR 510.2, 603.2c): each such creature is
/// a member of the batch for the player it damaged (the player in `data[1]`, `batch_by_data`), so the ability triggers once for each
/// player damaged, with the creatures that dealt it as the batch's objects.
fn flyer_you_control_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source: from, target: Target::Player(player), amount, kind, .. } = event else { return None };
    if kind.is_combat() && *amount > 0 && q.controller(*from) == me.controller && q.chars(*from).is(CardType::Creature) && q.chars(*from).has(Keyword::Flying) {
        Some(Fired { subject: Target::Object(*from), data: [0, player.0 as u32] })
    } else {
        None
    }
}

/// "Put a +1/+1 counter on each of those creatures and draw a card": the counters go on the batch's creatures all at once
/// (CR 608.2, 101.4), then the card is drawn.
fn counter_on_each_of_them_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let them = g.event_objects(item).to_vec();
    effects::counters_on_each(g, &them, CounterKind::PlusOne, 1);
    effects::draw(g, item, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, flyer_you_control_deals_combat_damage_to_player),
        counter_on_each_of_them_and_draw,
        "Whenever one or more creatures you control with flying deal combat damage to a player, put a +1/+1 counter on each of those creatures and draw a card.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::VULTURE_FEATHERED_FIEND
};
