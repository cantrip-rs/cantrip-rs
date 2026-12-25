use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Martha Jones and up to one other target creature can't be blocked this turn" (CR 509.1b, 611.2): an effect on each creature, not an
/// ability it gains (CR 113.1a).
fn this_and_the_target_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut done = Ok(());
    instruction(g, |g| done = effects::this_cant_be_blocked_this_turn(g, item).and_then(|()| effects::target_creature_cant_be_blocked_this_turn(g, item)));
    done
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| tokens::investigate(g, item.controller),
            "Woman Who Walked the Earth \u{2014} When Martha Jones enters, investigate.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
            this_and_the_target_cant_be_blocked,
            "Whenever you sacrifice a Clue, Martha Jones and up to one other target creature can't be blocked this turn.",
        )
        .targets(&[up_to_one(targets::other_creature_filter)]),
    ],
    ..oracle::MARTHA_JONES
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
