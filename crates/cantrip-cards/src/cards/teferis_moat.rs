use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures of the chosen color without flying can't attack you" (CR 508.1c, 702.9): "you" alone, so such a creature
/// may still attack a planeswalker you control. With no color chosen nothing is held back (CR 607.5a).
fn creatures_of_chosen_color_without_flying_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    if !matches!(at, Target::Player(p) if p == asker.controller) {
        return true;
    }
    let Some(color) = q.state().chosen_color(q.linked_to(asker)) else { return true };
    let chars = q.chars(attacker);
    !chars.colors.has(color) || chars.keywords.has(Keyword::Flying)
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    attack_rules: &[creatures_of_chosen_color_without_flying_cant_attack_you],
    ..oracle::TEFERIS_MOAT
};
