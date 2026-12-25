use cantrip_api::*;
use cantrip_oracle as oracle;

/// "As long as you control a permanent of each color, prevent all damage that would be dealt to you." (CR 615.1, 105.2): the
/// condition is that, among the permanents you control (CR 109.2), each of the five colors is the color of one of them. A
/// multicolored permanent counts for each of its colors and a colorless one for none (the card's ruling).
fn you_control_a_permanent_of_each_color(q: &dyn Query, asker: &Asker) -> bool {
    let mine = q.permanents_of(asker.controller);
    Color::ALL.iter().all(|c| mine.iter().any(|&p| q.chars(p).colors.has(*c)))
}

/// Damage dealt to you, by any source, while the condition holds.
fn damage_to_you_while_each_color(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Player(p) if p == asker.controller) && you_control_a_permanent_of_each_color(q, asker)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to you while you control a permanent of each color",
        applies: damage_to_you_while_each_color,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::SPIRIT_OF_RESISTANCE
};
