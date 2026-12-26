use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target opponent creates four 1/1 blue Faerie creature tokens with flying" (CR 111.1, 701.7): the tokens are created under
/// the targeted opponent's control, not the source's controller's.
fn target_opponent_creates_four_faeries(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        tokens::create(g, opponent, &tokens::FAERIE, 4)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            target_opponent_creates_four_faeries,
            "When this creature enters, target opponent creates four 1/1 blue Faerie creature tokens with flying.",
        )
        .targets(&[targets::OPPONENT]),
        ability(cost("{G}"), regenerate::this_effect, "{G}: Regenerate this creature."),
    ],
    ..oracle::HUNTED_TROLL
};

pub static EXTRA: &[&CardDef] = &[&tokens::FAERIE];
