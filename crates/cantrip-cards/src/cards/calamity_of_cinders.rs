use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Calamity of Cinders deals 6 damage to each untapped creature." (CR 120.3): every creature that is untapped as it resolves is
/// dealt 6 by the spell, all together as one event; a creature tapped to pay for it by convoke is spared.
fn six_damage_to_each_untapped_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where(g, item, 6, |g, id| !g.state().obj(id).tapped);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], six_damage_to_each_untapped_creature),
    ..oracle::CALAMITY_OF_CINDERS
};
