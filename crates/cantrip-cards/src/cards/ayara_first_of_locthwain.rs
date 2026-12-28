use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Ayara or another black creature you control" (CR 603.6a, 201.5): Ayara herself, whatever she is as she enters, or another
/// creature that enters under her controller's control and is black, read through the words of her text (CR 612.2).
fn this_or_another_black_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if triggers::this_enters(q, me.source, event).is_some() {
        return Fired::PLAIN;
    }
    triggers::another_creature_you_control_enters(q, me, event)
        .filter(|fired| fired.subject.object().is_some_and(|c| q.chars(c).colors.has(q.words(me.source).color(Color::Black))))
}

/// "Sacrifice another black creature" (CR 602.2b, 701.21a).
fn another_black_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    targets::filters::another_creature(q, asker, id) && q.chars(id).colors.has(q.words(asker.source).color(Color::Black))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_black_creature_you_control_enters),
            effects::each_opponent_loses_1_life_you_gain_1,
            "Whenever Ayara or another black creature you control enters, each opponent loses 1 life and you gain 1 life.",
        ),
        ability(
            TAP.and(sacrifice(1, another_black_creature)),
            |g, item| effects::draw(g, item, 1),
            "{T}, Sacrifice another black creature: Draw a card.",
        ),
    ],
    ..oracle::AYARA_FIRST_OF_LOCTHWAIN
};
