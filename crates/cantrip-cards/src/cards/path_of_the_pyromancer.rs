use cantrip_api::*;
use cantrip_mechanics::vote;
use cantrip_oracle as oracle;

/// "Discard all the cards in your hand. Add {R} for each card discarded this way, then draw that many cards plus one. Will of
/// the Planeswalkers." With an empty hand no mana is added and one card is drawn (the ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let discarded = count_u32(g.discard_hand(you).len());
    g.add_mana(you, Mana::R, discarded);
    g.draw(you, discarded + 1);
    vote::planeswalk_or_chaos(g, item, &CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["planeswalk", "chaos"], ..oracle::PATH_OF_THE_PYROMANCER };
