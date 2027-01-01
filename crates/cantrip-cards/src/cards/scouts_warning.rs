use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "The next creature card you play this turn can be played as though it had flash." (CR 601.3b, 611.2c, 702.8a), then "Draw a card."
/// (CR 121.1). The permission is the player's, chooses no card, and lasts until they play a creature card, whether or not that
/// needed it (the 2013-04-15 rulings). A creature land is played by it at any time they have priority on their own turn, while they
/// have a land play (CR 305.2-3; Dryad Arbor's 2021-03-19 ruling).
fn next_creature_card_as_though_flash_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature_cards = SpellsNamed::CardPlayed(TypeSet::of(&[CardType::Creature]));
    g.add_player_effect(item.controller, item.object, EffectKind::NextSpellAsThoughFlash(creature_cards), Duration::EndOfTurn);
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], next_creature_card_as_though_flash_then_draw), ..oracle::SCOUTS_WARNING };
