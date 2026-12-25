use cantrip_api::*;
use cantrip_mechanics::{choose, library, targets};
use cantrip_oracle as oracle;

/// "Exile up to five target permanent cards from your graveyard and separate them into two piles. An opponent chooses one of those
/// piles. Put that pile into your hand and the other into your graveyard." (CR 700.3, 608.2b-d): the targets still legal are exiled
/// together, and those that reached exile are separated by you; the opponent is chosen as it resolves (the rulings).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&targets::legal_objects(g, item));
    let exiled = library::still_exiled(g, &exiled);
    let verb = "chooses which of the two piles you put into your hand; the other goes into your graveyard";
    let (keep, rest) = choose::you_separate_an_opponent_chooses(g, item, exiled, verb)?;
    g.return_to_hand(&keep);
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD.between(0, 5)], effect), ..oracle::SPLIT_THE_SPOILS };
