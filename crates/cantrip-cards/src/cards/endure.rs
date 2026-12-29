use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Damage to you or to a permanent you control (CR 615.1, 109.2): "prevent all damage that would be dealt to you and permanents you control".
fn damage_to_you_or_your_permanents(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.target == Target::Player(asker.controller)
        || matches!(d.target, Target::Object(id) if q.is_on_battlefield(id) && q.controller(id) == asker.controller)
}

const YOU_AND_YOUR_PERMANENTS: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents damage to you and permanents you control",
    damage: "damage",
    of_it: None,
    applies: damage_to_you_or_your_permanents,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all damage that would be dealt to you and permanents you control this turn.",
};

/// Until end of turn (CR 611.2a).
fn prevent_damage_to_you_and_your_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_damage_to_you_and_your_permanents),
    granted_preventions: &[YOU_AND_YOUR_PERMANENTS],
    ..oracle::ENDURE
};
