use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

const DESTROY: Question = Question::new(
    "Destroy",
    "destroy the targeted permanents?",
    "Each one put into a graveyard gives its controller a 3/3 Elephant",
    "Destroy them",
    "Don't destroy",
);

/// "You may destroy up to three target noncreature permanents. For each permanent put into a graveyard this way, its
/// controller creates a 3/3 green Elephant creature token." (CR 701.8a, 608.2b, 608.2h): only the targets still legal are
/// destroyed, together; an indestructible or regenerated one, or one a replacement sent elsewhere, gives no Elephant (the
/// ruling), and "its controller" is its last one. The Elephants are made together (CR 101.4).
fn may_destroy_then_elephants(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = targets::legal_objects(g, item);
    if permanents.is_empty() || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DESTROY))? {
        return Ok(());
    }
    let left = g.destroy_all(&permanents);
    let buried = effects::put_into_a_graveyard(g, &left);
    g.end_sentence();
    let elephant = g.card_id(&tokens::ELEPHANT_3_3);
    let made: Vec<(CardId, PlayerId)> = buried.into_iter().map(|permanent| (elephant, g.controller(permanent))).collect();
    if !made.is_empty() {
        g.create_tokens_together(&made)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_destroy_then_elephants,
        "When this creature enters, you may destroy up to three target noncreature permanents. For each permanent put into a graveyard this way, its controller creates a 3/3 green Elephant creature token.",
    )
    .targets(&[targets::NONCREATURE_PERMANENT.between(0, 3)])],
    ..oracle::TERASTODON
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEPHANT_3_3];
