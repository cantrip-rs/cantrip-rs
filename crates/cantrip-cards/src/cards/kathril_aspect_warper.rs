use cantrip_api::*;
use cantrip_mechanics::{choose, keywords_they_have, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The keywords the text names, in its order.
const NAMED_KEYWORDS: [Keyword; 11] = [
    Keyword::Flying,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Hexproof,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Menace,
    Keyword::Reach,
    Keyword::Trample,
    Keyword::Vigilance,
];

/// "Put a flying counter on any creature you control if ... Repeat this process for ... Then put a +1/+1 counter on Kathril for each counter
/// put on a creature this way." (CR 608.2c, 608.2d): a creature chosen for each kind, one after another, and the counters really put counted.
fn put_aspects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut put = 0;
    let found = keywords_they_have::of_creature_cards_in_graveyard(g, item.controller, Keywords::of(&NAMED_KEYWORDS));
    for kind in found.counters(&NAMED_KEYWORDS) {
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
