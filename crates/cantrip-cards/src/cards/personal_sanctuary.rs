use cantrip_api::*;
use cantrip_oracle as oracle;

/// "During your turn, prevent all damage that would be dealt to you." (CR 615.1, 604.1): damage to its controller, while
/// it is that player's turn (`turn.active`). Damage on another player's turn is not prevented.
fn damage_to_you_on_your_turn(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    q.state().turn.active == asker.controller && matches!(d.target, Target::Player(p) if p == asker.controller)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to you during your turn",
        applies: damage_to_you_on_your_turn,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::PERSONAL_SANCTUARY
};
