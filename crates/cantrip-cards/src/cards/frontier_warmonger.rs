use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever one or more creatures attack one of your opponents or a planeswalker they control" (CR 508.1, 603.2c): the creatures
/// declared as attackers of one opponent or of that opponent's planeswalkers are one batch, a different batch for each opponent
/// (`data[1]` is the opponent). Any creature counts, whoever controls it; one attacking a battle does not.
fn creature_attacks_an_opponent_or_their_planeswalker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, defender, .. } = event else { return None };
    let attacked = match *defender {
        Target::Player(p) => p,
        Target::Object(id) if q.chars(id).is(CardType::Planeswalker) => q.controller(id),
        _ => return None,
    };
    q.state().opponents(me.controller).any(|o| o == attacked).then_some(Fired { subject: Target::Object(*attacker), data: [0, attacked.0 as u32] })
}

/// "Those creatures gain menace until end of turn" (CR 611.2c, 702.111): the creatures of the batch still on the battlefield as
/// the ability resolves.
fn those_creatures_gain_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = g.event_objects(item).to_vec();
    instruction(g, |g| {
        for creature in creatures {
            if g.is_on_battlefield(creature) {
                effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Menace);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creature_attacks_an_opponent_or_their_planeswalker),
        those_creatures_gain_menace,
        "Whenever one or more creatures attack one of your opponents or a planeswalker they control, those creatures gain menace until end of turn.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::FRONTIER_WARMONGER
};
