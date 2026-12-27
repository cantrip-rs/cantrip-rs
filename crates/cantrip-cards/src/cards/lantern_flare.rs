use cantrip_api::*;
use cantrip_mechanics::{cleave, effects, targets};
use cantrip_oracle as oracle;

/// "Lantern Flare deals X damage to target creature or planeswalker and you gain X life. [X is the number of creatures you
/// control.]" (CR 120.3, 119.3): cast for its cleave cost (CR 702.148a) the bracketed words are gone and X is the value announced
/// with the cleave cost (CR 107.3b). Otherwise X is the number of creatures its caster controls as it resolves (CR 608.2h). An
/// illegal target takes no damage, and the spell does nothing if that leaves it no legal target (CR 608.2b).
fn damage_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = if cleave::cleaved(g, item.object) {
        u32::from(item.x)
    } else {
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count() as u32
    };
    effects::damage_target_and_gain_life(g, item, x, x as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], damage_and_gain_life),
    ways: &[cleave::way(mana("{X}{R}{W}"), "Cleave {X}{R}{W}")],
    ..oracle::LANTERN_FLARE
};
