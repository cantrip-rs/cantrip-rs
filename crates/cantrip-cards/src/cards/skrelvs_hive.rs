use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "You lose 1 life and create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and 'This token can't
/// block.'" (CR 119.3, 111.1).
fn lose_a_life_and_make_a_mite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    tokens::create(g, item.controller, &tokens::PHYREXIAN_MITE, 1)?;
    Ok(())
}

/// "As long as an opponent has three or more poison counters, creatures you control with toxic" (CR 207.2c, 613.1f): toxic as the
/// earlier effects made it, so toxic another effect gives counts; "an opponent" is the Hive's controller's.
fn your_toxic_creatures_while_corrupted(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let you = q.state().obj(source).controller;
    so_far.toxic > 0
        && statics::your_creatures(q, source, affected, so_far)
        && q.state().opponents(you).any(|opponent| q.state().player(opponent).poison() >= 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        lose_a_life_and_make_a_mite,
        "At the beginning of your upkeep, you lose 1 life and create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\"",
    )],
    statics: &[static_ability(
        Layer::Ability,
        your_toxic_creatures_while_corrupted,
        statics::have_lifelink,
        "Corrupted \u{2014} As long as an opponent has three or more poison counters, creatures you control with toxic have lifelink.",
    )],
    ..oracle::SKRELVS_HIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
