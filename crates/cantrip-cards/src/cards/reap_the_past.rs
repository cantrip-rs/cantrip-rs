use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Return X cards at random from your graveyard to your hand. Exile Reap the Past." (CR 107.3, 701.13a): X different cards
/// drawn at random as the spell resolves, the whole graveyard where it holds no more (the ruling), all returned at once. The
/// spell is on the stack as it does (the ruling) and goes to exile after.
fn reap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut graveyard: Vec<ObjectId> = g.graveyard_of(item.controller).to_vec();
    let mut chosen = Vec::new();
    while chosen.len() < item.x as usize {
        let Some(card) = library::random_of(g, &graveyard) else { break };
        graveyard.retain(|&other| other != card);
        chosen.push(card);
    }
    g.return_to_hand(&chosen);
    g.end_sentence();
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], reap), ..oracle::REAP_THE_PAST };
