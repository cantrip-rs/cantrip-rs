use cantrip_api::*;
use cantrip_mechanics::{lands, prevention, statics, triggers};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt this turn to Dogs you control" (CR 615.1, 611.2c): the set is judged as each
/// damage would be dealt, so a Dog that arrives later is covered; "Dog" reads as the effect's words read (CR 612.2).
fn combat_damage_to_dogs_you_control(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    let dog = q.words(asker.source).subtype(Subtype::Dog);
    d.combat
        && matches!(d.target, Target::Object(id) if q.is_on_battlefield(id) && q.controller(id) == asker.controller && q.chars(id).has_subtype(dog))
}

fn prevent_damage_to_dogs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    granted_preventions: &[GrantedPreventionDef {
        applies: combat_damage_to_dogs_you_control,
        ..prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn to Dogs you control.")
    }],
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Dog) }>,
        statics::plus_pt::<1, 1>,
        "Other Dogs you control get +1/+1.",
    )],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        prevent_damage_to_dogs,
        "Whenever this creature attacks, prevent all combat damage that would be dealt this turn to Dogs you control.",
    )],
    ..oracle::PACK_LEADER
};
