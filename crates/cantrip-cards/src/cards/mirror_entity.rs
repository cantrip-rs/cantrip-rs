use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{X}: Until end of turn, creatures you control have base power and toughness X/X and gain all creature types." The creatures
/// the controller has as the ability resolves each get two continuous effects until the cleanup step (CR 514.2, 611.2c): X/X in
/// layer 7b (CR 613.4b) and the types in layer 4 (CR 613.1d). One sentence, so one instruction (CR 613.6); a creature that
/// enters later is not affected (CR 611.2c). With X = 0 they all become 0/0 (the state-based action does the rest, CR 704.5f).
fn creatures_you_control_are_x_x_of_every_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as i32;
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::SetPt(x, x), Duration::EndOfTurn);
            g.add_effect(item.object, id, EffectKind::AddAllCreatureTypes, Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// Changeling is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}"),
        creatures_you_control_are_x_x_of_every_type,
        "{X}: Until end of turn, creatures you control have base power and toughness X/X and gain all creature types.",
    )],
    ..oracle::MIRROR_ENTITY
};
