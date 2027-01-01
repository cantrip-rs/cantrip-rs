use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets::filters, tokens, triggers};
use cantrip_oracle as oracle;

/// "Another creature or a Blood token" (CR 701.21a, 111.10g): a Blood token is an artifact token with the subtype Blood, whatever
/// else it is (the ruling).
fn another_creature_or_a_blood_token(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    filters::another_creature(q, asker, id) || (q.obj(id).token && chars.is(CardType::Artifact) && chars.has_subtype(Subtype::Blood))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever Anje and/or one or more other Vampires you control enter" (CR 603.2c): once for those entering together.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Vampire) }>),
            |g, item| tokens::create_blood(g, item.controller),
            "Whenever Anje and/or one or more other Vampires you control enter, create a Blood token. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1)
        .once_per_batch(),
        ability(
            cost("{2}").and(Cost::sacrifice(1, another_creature_or_a_blood_token)),
            effects::each_opponent_loses_life_you_gain_life::<2>,
            "{2}, Sacrifice another creature or a Blood token: Each opponent loses 2 life and you gain 2 life.",
        ),
    ],
    ..oracle::ANJE_MAID_OF_DISHONOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
