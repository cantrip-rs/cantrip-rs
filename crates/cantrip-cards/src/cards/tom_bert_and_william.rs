use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, enduring};
use cantrip_oracle as oracle;

/// "They're an artifact": what it returns as (`EntersAs`), from the moment it enters (CR 614.12): exactly the card type artifact, so
/// it is no creature (CR 205.1a) and loses its creature types, and stays one for as long as it is that object (CR 611.2a, 613.1d).
static AN_ARTIFACT: EntersAs = EntersAs { types: Some(TypeSet::of(&[CardType::Artifact])), ..EntersAs::NONE };

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(sacrifice(1, filters::another_creature)),
            // "Draw cards equal to the sacrificed creature's power, then discard a card" (CR 608.2h): its last-known power (the ruling).
            effects::draw_sacrificed_creatures_power_then_discard::<1>,
            "{1}, Sacrifice another creature: Draw cards equal to the sacrificed creature's power, then discard a card.",
        ),
        // "If they were a creature" (CR 603.4, 700.4): an intervening "if" about what it last was on the battlefield, so it does
        // not trigger when it dies as the artifact it has become.
        triggered(
            when(EventMask::ZONE_CHANGE, enduring::dies_as_a_creature),
            |g, item| effects::return_it_as(g, item, &AN_ARTIFACT),
            "When Tom, Bert, and William die, if they were a creature, return them to the battlefield. They're an artifact.",
        ),
    ],
    ..oracle::TOM_BERT_AND_WILLIAM
};
