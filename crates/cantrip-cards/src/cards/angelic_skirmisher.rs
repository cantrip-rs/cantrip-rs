use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers};
use cantrip_oracle as oracle;

/// "Choose first strike, vigilance, or lifelink. Creatures you control gain that ability until end of turn." (CR 608.2d,
/// 611.2c): chosen as the ability resolves, and the creatures are those its controller controls then (the rulings).
fn creatures_gain_the_chosen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = choose::option(g, item.controller, item.object, item.ability.card, 0..3)?;
    let keyword = [Keyword::FirstStrike, Keyword::Vigilance, Keyword::Lifelink][usize::from(chosen)];
    effects::creatures_you_control_gain(g, item, &[keyword]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["First strike", "Vigilance", "Lifelink"],
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        creatures_gain_the_chosen,
        "At the beginning of each combat, choose first strike, vigilance, or lifelink. Creatures you control gain that ability until end of turn.",
    )],
    ..oracle::ANGELIC_SKIRMISHER
};
