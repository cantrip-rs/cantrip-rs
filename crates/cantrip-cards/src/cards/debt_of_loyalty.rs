use cantrip_api::*;
use cantrip_mechanics::{regenerate, replacements, targets};
use cantrip_oracle as oracle;

/// "You gain control of that creature if it regenerates this way." (CR 611.2a, 701.19c): when this shield is the one used, not when it
/// is created, nor when another saves the creature. The control has no duration.
fn gain_control_of_it(g: &mut dyn Game, asker: &Asker, affected: ObjectId, _: &[Replaced]) -> Vec<Together> {
    g.gain_control(asker.source, affected, asker.controller, Duration::Indefinite);
    Vec::new()
}

const TEXT: &str = "Regenerate target creature. You gain control of that creature if it regenerates this way.";

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], replacements::make_replacement_about_target_this_turn),
    granted_replacements: &[regenerate::shield_with_more(gain_control_of_it, TEXT)],
    ..oracle::DEBT_OF_LOYALTY
};
