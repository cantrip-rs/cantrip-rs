use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, lands, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Target opponent loses half their life, rounded up. If this spell was kicked, you gain life equal to the life lost this
/// way." (CR 107.1a, 119.3, 702.33d): what was really lost.
fn tribute(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let lost = effects::lose_half_their_life(g, opponent);
    if item.kicked > 0 {
        g.gain_life(item.controller, lost);
    }
    Ok(())
}

/// "Kicker—Tap an untapped Vampire you control." (CR 702.33a): not the {T} symbol, so a Vampire that came under its
/// controller's control this turn may be tapped (CR 302.6).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], tribute),
    optional_cost: Some(kicker::non_mana(tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>))),
    labels: &["Cast without kicker", "Kicker\u{2014}Tap an untapped Vampire you control"],
    ..oracle::BLOOD_TRIBUTE
};
