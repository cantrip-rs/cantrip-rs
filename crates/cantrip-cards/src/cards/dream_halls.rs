use cantrip_api::*;
use cantrip_oracle as oracle;

/// "A card that shares a color with that spell" (CR 105.2): asked of a card in the caster's hand (`card`) for the spell the cost is
/// paid for (`asker.source`), with the colors the spell has as it is cast (an Adventure's own, CR 716.3a). A colorless spell
/// shares none, and a card in hand has the colors of its own front face or whole.
fn shares_a_color_with_that_spell(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.chars(card).colors.intersects(q.chars(asker.source).colors)
}

/// "Rather than pay the mana cost for a spell, its controller may discard a card that shares a color with that spell" (CR 118.9,
/// 601.2b): an alternative cost for every spell any player casts, from whatever zone. It takes the place of the mana cost alone:
/// additional costs and what raises the total are still paid (CR 118.9d, the ruling), and X is 0 (CR 107.3b).
pub static CARD: CardDef = CardDef {
    spell_alternatives: &[SpellAlternative {
        text: "Discard a card that shares a color with that spell",
        applies: |_, _, _, _| true,
        cost: InsteadOfManaCost::Cost(discard(1, shares_a_color_with_that_spell)),
        flash: false,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::DREAM_HALLS
};
