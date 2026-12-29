use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You gain life equal to the number of creatures on the battlefield plus the number of artifacts on the battlefield." (CR 119.3,
/// 608.2h): every player's, counted as this resolves; an artifact creature counts once in each number (the ruling).
fn report(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let battlefield = g.state().battlefield().to_vec();
    let creatures = battlefield.iter().filter(|&&id| g.chars(id).is(CardType::Creature)).count();
    let artifacts = battlefield.iter().filter(|&&id| g.chars(id).is(CardType::Artifact)).count();
    g.gain_life(item.controller, (creatures + artifacts) as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], report), ..oracle::WAR_REPORT };
