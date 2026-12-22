use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "Target creature attacks this turn if able" (CR 508.1d, 611.2a): this card's lasting rule 0 is on the target until end of
/// turn.
fn target_attacks_this_turn_if_able(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_attacks_this_turn_if_able),
    splice: Some(Splice::onto_arcane(cost("{R}"))),
    lasting_rules: &[combat::MUST_ATTACK_THIS_TURN],
    ..oracle::INTO_THE_FRAY
};
