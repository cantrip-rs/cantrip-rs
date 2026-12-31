use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal a Knight, Aura, Equipment, or legendary artifact card from among them
/// and put it into your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4): one card may be
/// taken, revealed, and the rest go to the bottom in a random order.
fn look_for_a_knight_aura_equipment_or_legendary_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let knight = g.words(item.object).subtype(Subtype::Knight);
    library::look_at_top(
        g,
        item.controller,
        item.object,
        5,
        (0, 1),
        true,
        |c| c.has_subtype(knight) || c.has_subtype(Subtype::Aura) || c.has_subtype(Subtype::Equipment) || (c.is(CardType::Artifact) && c.supertypes.legendary),
        library::Rest::BottomRandom,
    )?;
    Ok(())
}

/// "If you control another Knight" (CR 603.4): an intervening "if" on the enters trigger, read as the trigger is put on the stack and
/// again as it resolves. The Contender itself is not another Knight.
fn you_control_another_knight(q: &dyn Query, asker: &Asker) -> bool {
    let knight = q.words(asker.source).subtype(Subtype::Knight);
    q.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && q.chars(id).has_subtype(knight))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        look_for_a_knight_aura_equipment_or_legendary_artifact,
        "When this creature enters, if you control another Knight, look at the top five cards of your library. You may reveal a Knight, Aura, Equipment, or legendary artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )
    .condition(you_control_another_knight)],
    ..oracle::ACCLAIMED_CONTENDER
};
