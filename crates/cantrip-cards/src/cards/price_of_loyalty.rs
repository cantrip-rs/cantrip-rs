use cantrip_api::*;
use cantrip_mechanics::{effects, pump, spent, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If mana from a
/// Treasure was spent to cast this spell, that creature gets +2/+0 until end of turn." (CR 613.1b, 611.2a, 613.4c, 702.10): the Act
/// of Treason effect, then the pump if the spell's own payment had a Treasure's mana in it (CR 601.2h, 106.3). Nothing at all if the
/// target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = effects::gain_control_untap_haste(g, item) else { return Ok(()) };
    g.end_sentence();
    if spent::mana_from_a_treasure_spent_to_cast(g, item.object) {
        pump(g, item.object, creature, 2, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::PRICE_OF_LOYALTY
};
