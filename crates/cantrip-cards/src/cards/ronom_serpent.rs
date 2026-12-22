use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "This creature can't attack unless defending player controls a snow land." (CR 508.1c): a rule of this creature, so
/// it binds only this creature as an attacker. The defending player is read as the attack names it (CR 508.5, a battle's protector
/// included), and must control a snow land (CR 205.4g). The same shape as `lands::attack_rule_defender_controls`, which asks for a
/// land type rather than the snow supertype.
fn attack_rule_defender_controls_snow_land(q: &dyn Query, asker: &Asker, attacker: ObjectId, defender: Target) -> bool {
    attacker != asker.source
        || defending_player_of(q.state(), defender).is_none_or(|player| lands::controls_snow_land(q, player))
}

/// "When you control no snow lands, sacrifice this creature." (CR 603.8): a state trigger, true while its controller controls no
/// snow land. The Serpent itself is not a land, so it does not count toward its own condition.
fn you_control_no_snow_lands(q: &dyn Query, asker: &Asker) -> bool {
    !lands::controls_snow_land(q, asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(you_control_no_snow_lands, effects::sacrifice_self, "When you control no snow lands, sacrifice this creature.")],
    attack_rules: &[attack_rule_defender_controls_snow_land],
    ..oracle::RONOM_SERPENT
};
