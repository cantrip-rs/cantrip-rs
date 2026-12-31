use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast if an opponent controls no basic lands." (CR 601.2f, 118.7a): any one opponent will do,
/// and it is {1} however many have none (the ruling).
fn cheaper_if_an_opponent_controls_no_basic_lands(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let none = q.state().opponents(player).any(|opponent| {
        !q.permanents_of(opponent).into_iter().any(|id| {
            let chars = q.chars(id);
            chars.is(CardType::Land) && chars.supertypes.basic
        })
    });
    if none { CostDelta::less(1) } else { CostDelta::NONE }
}

/// Hagra Broodpit: "This land enters tapped. {T}: Add {B}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::B), "{T}: Add {B}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::HAGRA_BROODPIT
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target),
    own_cost_changes: &[cheaper_if_an_opponent_controls_no_basic_lands],
    back: Some(&BACK),
    ..oracle::HAGRA_MAULING
};
