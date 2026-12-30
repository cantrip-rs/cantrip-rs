use cantrip_api::*;
use cantrip_mechanics::{choose, keywords_of_creature_cards_in_graveyard, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The kinds of counter to put, in the printed order (CR 122.1b): one for each named keyword a creature card in your graveyard has. A card
/// with "hexproof from [quality]" has a hexproof ability (CR 702.11e), and gives a counter of that same one (the ruling).
fn kinds_to_put(g: &dyn Game, you: PlayerId) -> Vec<CounterKind> {
    let (present, hexproof_from) = keywords_of_creature_cards_in_graveyard(g, you);
    let kinds = |has: &dyn Fn(CounterKind) -> bool| CounterKind::KEYWORDS.into_iter().filter(|&kind| has(kind)).collect::<Vec<_>>();
    let mut put: Vec<CounterKind> = present.iter().flat_map(|&keyword| kinds(&|kind| kind.keyword() == Some(keyword))).collect();
    let after_hexproof = present.iter().take_while(|&&k| matches!(k, Keyword::Flying | Keyword::FirstStrike | Keyword::DoubleStrike | Keyword::Deathtouch | Keyword::Hexproof)).count();
    put.splice(after_hexproof..after_hexproof, kinds(&|kind| kind.hexproof_from().is_some_and(|quality| hexproof_from.has(quality))));
    put
}

/// "Put a flying counter on any creature you control if ... Repeat this process for ... Then put a +1/+1 counter on Kathril for each counter
/// put on a creature this way." (CR 608.2c, 608.2d): a creature chosen for each kind, one after another, and the counters really put counted.
fn put_aspects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut put = 0;
    for kind in kinds_to_put(g, item.controller) {
        let creatures = choose::creatures_of(g, item.controller);
        let chosen = choose::select(g, item.controller, item.object, Purpose::PutCounters(kind, 1), creatures, select::cards(select::exactly(1)))?;
        for creature in chosen {
            let before = g.obj(creature).counters(kind);
            g.add_counters(creature, kind, 1);
            put += i32::from(g.obj(creature).counters(kind)) - i32::from(before);
            g.end_sentence();
        }
    }
    if is_live(g, item.object) {
        g.add_counters(item.object, CounterKind::PlusOne, put);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_aspects,
        "When Kathril enters, put a flying counter on any creature you control if a creature card in your graveyard has flying. Repeat this process for first strike, double strike, deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance. Then put a +1/+1 counter on Kathril for each counter put on a creature this way.",
    )],
    ..oracle::KATHRIL_ASPECT_WARPER
};
