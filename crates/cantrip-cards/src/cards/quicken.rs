use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "The next sorcery spell you cast this turn can be cast as though it had flash." (CR 601.3b, 702.8a): a permission the next
/// sorcery uses up, whether or not it needed it. "Draw a card."
fn next_sorcery_has_flash_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sorcery = SpellsNamed::WithType(TypeSet::of(&[CardType::Sorcery]));
    g.add_player_effect(item.controller, item.object, EffectKind::NextSpellAsThoughFlash(sorcery), Duration::EndOfTurn);
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], next_sorcery_has_flash_then_draw), ..oracle::QUICKEN };
