use cantrip_api::*;
use cantrip_mechanics::{attach, strive, targets};
use cantrip_oracle as oracle;

/// "Exile any number of target creatures and all Auras attached to them" (CR 406.2, 608.2b, 303.4): the creatures still legal targets and
/// every Aura attached to one of them, whoever controls it, all in one move.
fn exile_them_and_their_auras(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut exiling = targets::legal_objects(g, item);
    let auras: Vec<ObjectId> = exiling.iter().flat_map(|&creature| attach::auras_attached_to(g, item.object, creature)).collect();
    exiling.extend(auras);
    g.exile_all(&exiling);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {2}{B} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{2}{B}"))],
    spell: spell(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)], exile_them_and_their_auras),
    ..oracle::SILENCE_THE_BELIEVERS
};
