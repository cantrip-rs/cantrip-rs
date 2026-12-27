use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers, vote};
use cantrip_oracle as oracle;

/// "For each evidence vote, investigate. For each bribery vote, create a Treasure token." An investigation is an action of its
/// own for each vote (CR 701.16a); the Treasures are created together.
fn evidence_or_bribery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [evidence, bribery] = vote::for_options::<2>(g, item, &CARD)?.map(|voters| count_u32(voters.len()));
    for _ in 0..evidence {
        tokens::investigate(g, item.controller)?;
    }
    if bribery > 0 {
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, bribery, false)?;
    }
    Ok(())
}

/// "While voting, you may vote an additional time" is `PlayRule::AdditionalVotes`, for any vote while Tivit is on the battlefield.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::AdditionalVotes(1)],
    abilities: &[
        triggers::ward::<3>("Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
        triggered(
            triggers::THIS_ENTERS_OR_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            evidence_or_bribery,
            "Council's dilemma — Whenever Tivit enters or deals combat damage to a player, starting with you, each player votes for evidence or bribery. For each evidence vote, investigate. For each bribery vote, create a Treasure token.",
        ),
    ],
    labels: &["evidence", "bribery"],
    ..oracle::TIVIT_SELLER_OF_SECRETS
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::TREASURE];
