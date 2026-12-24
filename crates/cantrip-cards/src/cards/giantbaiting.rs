use cantrip_api::*;
use cantrip_mechanics::{conspire, delayed, tokens};
use cantrip_oracle as oracle;

/// "Create a 4/4 red and green Giant Warrior creature token with haste" (CR 111.1); the token is carried to its delayed
/// exile by object identity (CR 603.7c, 400.7).
fn create_giant_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let created = tokens::create(g, item.controller, &tokens::GIANT_WARRIOR, 1)?;
    delayed::at_next_end_step_about(g, item, 0, &created);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::GIANT_WARRIOR];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_giant_warrior),
    optional_cost: Some(conspire::OPTIONAL),
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[conspire::printed("Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it.)")],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::GIANTBAITING
};
