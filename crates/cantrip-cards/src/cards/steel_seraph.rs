use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature you control gains your choice of flying, vigilance, or lifelink until end of turn." The choice is made as the
/// ability resolves (CR 608.2d), and nothing is done if the target is no longer legal (CR 608.2b).
fn gain_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_your_choice_until_end_of_turn(g, item, &CARD, creature, &[Keyword::Flying, Keyword::Vigilance, Keyword::Lifelink])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            gain_choice,
            "At the beginning of combat on your turn, target creature you control gains your choice of flying, vigilance, or lifelink until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    labels: &["Flying", "Vigilance", "Lifelink"],
    ..oracle::STEEL_SERAPH
};
