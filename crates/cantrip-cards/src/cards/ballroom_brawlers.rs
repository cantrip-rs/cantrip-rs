use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature and up to one other target creature you control both gain your choice of first strike or lifelink until end of
/// turn" (CR 608.2d, 611.2a): one choice as the ability resolves, for both creatures (the ruling); with no target this creature
/// gains it alone.
fn both_gain_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let choice = choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])?;
    let keyword = [Keyword::FirstStrike, Keyword::Lifelink][choice as usize];
    let target = targets::object(g, item, 0);
    instruction(g, |g| {
        for creature in [Some(item.object), target].into_iter().flatten() {
            effects::gain_until_end_of_turn(g, item.object, creature, keyword);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        both_gain_your_choice,
        "Whenever this creature attacks, this creature and up to one other target creature you control both gain your choice of first strike or lifelink until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL.between(0, 1)])],
    labels: &["First strike", "Lifelink"],
    ..oracle::BALLROOM_BRAWLERS
};
