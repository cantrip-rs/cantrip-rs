use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::has_delayed_ability;
use cantrip_mechanics::{history, targets};
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to target creature. If a colorless creature is dealt damage this way, tap it." (CR 120.3,
/// 614.9, 105.2): the equipped creature is the source, and "it" is whichever creature the damage really reached, read from the
/// damage events of this resolution - none when it was prevented, another one when it was redirected. Colorless is read
/// through the layers.
fn deal_1_and_tap_a_colorless_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    g.damage(item.object, item.target(0), 1);
    for id in history::permanents_dealt_damage_by(g.history(), item.object, before) {
        let chars = g.chars(id);
        if chars.is(CardType::Creature) && chars.colors == ColorSet::NONE {
            g.tap(id);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    // The ability the equipped creature has (CR 613.1f), its own, so its controller controls and pays for it (CR 113.8).
    delayed: &[ability(
        cost("{2}").and(TAP),
        deal_1_and_tap_a_colorless_creature,
        "{2}, {T}: This creature deals 1 damage to target creature. If a colorless creature is dealt damage this way, tap it.",
    )
    .targets(&[targets::CREATURE])],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_delayed_ability::<0>,
        "Equipped creature has \"{2}, {T}: This creature deals 1 damage to target creature. If a colorless creature is dealt damage this way, tap it.\"",
    )],
    ..oracle::PATHWAY_ARROWS
};
