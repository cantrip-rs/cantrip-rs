use cantrip_api::*;
use cantrip_mechanics::{most_with_the_same_name, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, create a token that's a copy of enchanted artifact. Then if you control eight or more
/// artifacts with the same name as one another, you win the game." (CR 707.2, 111.1, 608.2c, 104.2b): the artifact this Aura
/// is attached to as the ability resolves, or was as it last existed if the Aura has left. An artifact that left with the
/// Aura, or after it, is copied as it last existed (CR 608.2h, 113.7a); an Aura whose artifact left first was attached to
/// nothing, so no token is created, and the artifacts are counted all the same (the card's rulings of 2017-02-09). Any name
/// counts, the enchanted artifact's or not. "You" is the ability's controller, whoever controls the Aura by then (CR 603.3a).
fn produce(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(artifact) = g.last_attached_to(item.object) {
        let values = g.copiable_values(artifact);
        g.create_token_copies_of(values, item.controller, 1)?;
    }
    g.end_sentence();
    let artifacts: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact)).collect();
    if most_with_the_same_name(g, &artifacts) >= 8 {
        g.win_game(item.controller);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::ARTIFACT_YOU_CONTROL),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        produce,
        "At the beginning of your upkeep, create a token that's a copy of enchanted artifact. Then if you control eight or more artifacts with the same name as one another, you win the game.",
    )],
    ..oracle::MECHANIZED_PRODUCTION
};
