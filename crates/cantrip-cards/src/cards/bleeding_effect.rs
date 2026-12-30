use cantrip_api::*;
use cantrip_mechanics::{keywords_of_creature_cards_in_graveyard, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "Creatures you control gain flying until end of turn if a creature card in your graveyard has flying. The same is true for ..."
/// (CR 404.1, 611.2c): each named keyword a creature card in your graveyard has as this resolves is given to the creatures you control
/// then, and to none that enters later. "Hexproof from [quality]" is a hexproof ability (CR 702.11e), and it is given with its
/// quality (the ruling).
fn gain_keywords_of_creature_cards_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (present, hexproof_from) = keywords_of_creature_cards_in_graveyard(&*g, item.controller);
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&present)), Duration::EndOfTurn);
            if !hexproof_from.is_empty() {
                g.add_effect(item.object, id, EffectKind::HexproofFrom(hexproof_from), Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        gain_keywords_of_creature_cards_in_your_graveyard,
        "At the beginning of combat on your turn, creatures you control gain flying until end of turn if a creature card in your graveyard has flying. The same is true for first strike, double strike, deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.",
    )],
    ..oracle::BLEEDING_EFFECT
};
