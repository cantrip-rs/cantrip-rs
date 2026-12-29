use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Singe deals 1 damage to target creature. That creature becomes black until end of turn." Black alone, in place of its other
/// colors (CR 105.3), whether or not the damage was dealt; with no legal target nothing happens (CR 608.2b).
fn damage_then_becomes_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.damage(item.object, Target::Object(creature), 1);
    g.end_sentence();
    let black = g.words(item.object).color(Color::Black);
    g.add_effect(item.object, creature, EffectKind::SetColors(ColorSet::of(black)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_then_becomes_black),
    ..oracle::SINGE
};
