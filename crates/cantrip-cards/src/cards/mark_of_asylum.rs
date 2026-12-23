use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Prevent all noncombat damage that would be dealt to creatures you control." (CR 615.1, 120.2): damage that is not combat
/// damage (`!combat`: from a spell or an ability), to a creature on the battlefield that you control. Unlike Crystal
/// Barricade's "other creatures", it names every creature you control; combat damage to them is not prevented, nor is damage
/// to a player.
fn noncombat_to_creatures_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    !d.combat
        && matches!(d.target, Target::Object(id) if q.is_on_battlefield(id) && statics::creature_you_control(q, asker, id))
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all noncombat damage that would be dealt to creatures you control",
        applies: noncombat_to_creatures_you_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::MARK_OF_ASYLUM
};
