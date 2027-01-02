use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent loses 1 life for each attacking creature you control. You gain that much life." (CR 119.3, 608.2h): your
/// attacking creatures are counted as the spell resolves, and what you gain is the life that was actually lost (none for an
/// opponent whose life total can't change, CR 119.7).
fn shriek(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let attackers = g.permanents_of(item.controller).into_iter().filter(|&id| g.is_attacking(id) && g.chars(id).is(CardType::Creature)).count();
    let lost = g.lose_life_together(&[(opponent, attackers as i32)]);
    g.end_sentence();
    effects::gain_life(g, item, lost)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], shriek), ..oracle::FOUL_TONGUE_SHRIEK };
