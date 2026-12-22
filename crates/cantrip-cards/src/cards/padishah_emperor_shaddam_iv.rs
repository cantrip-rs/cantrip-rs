use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost}?", "If you do, create a Treasure token", "Pay {cost}", "Don't pay");

/// "You may pay 1 life. If you do, create a Treasure token." (CR 118.12, 119.4).
fn may_pay_1_life_for_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, life(1), &PAY)? {
        tokens::create_a_treasure(g, item)?;
    }
    Ok(())
}

/// "Target creature with the greatest power among creatures your opponents control" (CR 115.1, 208.1): of all the opponents'
/// creatures together, any of those tied, judged again as the ability resolves (CR 608.2b).
fn greatest_power_among_your_opponents_creatures(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let theirs = || {
        q.state().opponents(asker.controller).flat_map(|p| q.permanents_of(p)).filter(|&id| q.chars(id).is(CardType::Creature))
    };
    matches!(t, Target::Object(id) if theirs().any(|it| it == id) && theirs().all(|it| q.chars(it).power <= q.chars(id).power))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::become_monarch, "When Padishah Emperor Shaddam IV enters, you become the monarch."),
        // "While you're the monarch" is part of what triggers this, not an intervening "if": it is not asked again (CR 603.4).
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_creature_dies),
            may_pay_1_life_for_a_treasure,
            "Whenever another nontoken creature dies while you're the monarch, you may pay 1 life. If you do, create a Treasure token.",
        )
        .only_if(monarch::you_are_the_monarch),
        triggered(
            triggers::YOUR_END_STEP,
            effects::destroy_first_target,
            "At the beginning of your end step, destroy target creature with the greatest power among creatures your opponents control.",
        )
        .targets(&[target(greatest_power_among_your_opponents_creatures)]),
    ],
    ..oracle::PADISHAH_EMPEROR_SHADDAM_IV
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
