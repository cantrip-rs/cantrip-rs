use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

/// "Hellbent — This creature can attack as though it didn't have defender as long as you have no cards in hand." (CR 508.1c,
/// 702.3b): this creature only, judged on its controller's hand when attackers are declared. A card drawn after that does not take
/// it out of combat.
fn attacks_despite_defender_while_no_cards_in_hand(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && you_have_no_cards_in_hand(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), effects::this_gets::<1, 1>, "{B}: This creature gets +1/+1 until end of turn.")],
    attacks_despite_defender: &[attacks_despite_defender_while_no_cards_in_hand],
    ..oracle::SLITHERING_SHADE
};
