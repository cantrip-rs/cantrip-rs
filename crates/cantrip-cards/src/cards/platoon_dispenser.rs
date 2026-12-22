use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::YOUR_END_STEP, unearth};
use cantrip_oracle as oracle;

/// The end step's intervening "if" (CR 603.4): two or more creatures its controller controls besides Platoon Dispenser itself,
/// checked as the end step begins and again as the ability resolves.
fn two_other_creatures(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().filter(|&id| id != asker.source && q.chars(id).is(CardType::Creature)).count() >= 2
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOUR_END_STEP, |g, item| effects::draw(g, item, 1), "At the beginning of your end step, if you control two or more other creatures, draw a card.")
            .condition(two_other_creatures),
        ability(cost("{3}{W}"), tokens::create_a_soldier_artifact, "{3}{W}: Create a 1/1 colorless Soldier artifact creature token."),
        unearth::ability(mana("{2}{W}{W}"), "Unearth {2}{W}{W}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::PLATOON_DISPENSER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ARTIFACT];
