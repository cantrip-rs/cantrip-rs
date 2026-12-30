use cantrip_api::*;
use cantrip_mechanics::{protection, statics};
use cantrip_oracle as oracle;

/// "If a nontoken creature would die" (CR 614.1a, 700.4): any player's, Rayami among them, whatever kind of card it is.
fn a_nontoken_creature_would_die(q: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.from.is(ZoneKind::Battlefield) && z.to.is(ZoneKind::Graveyard) && !q.obj(z.object).token && q.chars(z.object).is(CardType::Creature)
}

/// "... exile that card with a blood counter on it instead."
fn exile_it_with_a_blood_counter(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::exile(q.obj(z.object).owner);
        z.counters[CounterKind::Blood as usize] += 1;
    }
}

/// "As long as an exiled creature card with a blood counter on it has flying, Rayami has flying. The same is true for ..." (CR
/// 613.1f): every such card in exile, whoever owns it and whatever put the counter there (the ruling).
fn keywords_of_the_fallen(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let state = q.state();
    for player in state.seats() {
        for &card in state.zone(Zone::exile(player)) {
            let exiled = state.obj(card);
            if exiled.counters(CounterKind::Blood) > 0 && exiled.is_card() && q.chars(card).is(CardType::Creature) {
                protection::gain_its_keywords(q, card, chars);
            }
        }
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        a_nontoken_creature_would_die,
        exile_it_with_a_blood_counter,
        "exiles a creature that would die, with a blood counter on it",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        keywords_of_the_fallen,
        "As long as an exiled creature card with a blood counter on it has flying, Rayami has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance.",
    )],
    ..oracle::RAYAMI_FIRST_OF_THE_FALLEN
};
