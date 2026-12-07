use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you create a token" (CR 701.7a, 111.2, 603.2c): one trigger for each token created, a creation and not an entry,
/// by the token's creator, its owner.
fn you_create_a_token(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::created_by(q, me.controller, event).and(Fired::PLAIN)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_food_token, "When this creature enters, create a Food token."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_create_a_token),
            effects::plus_one_counter_on_target,
            "Whenever you create a token, put a +1/+1 counter on target creature you control other than this creature.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::ROSIE_COTTON_OF_SOUTH_LANE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
