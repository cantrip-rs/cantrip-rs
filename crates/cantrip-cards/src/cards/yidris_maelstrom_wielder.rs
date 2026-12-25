use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, effects, triggers};
use cantrip_oracle as oracle;

fn spell_from_your_hand(q: &dyn Query, _: &Asker, spell: ObjectId, you: PlayerId) -> bool {
    cast_from_your_hand(q, spell, you)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::your_spells_gain_this_turn,
        "Whenever Yidris deals combat damage to a player, as you cast spells from your hand this turn, they gain cascade. (When you cast the spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)",
    )],
    delayed: &[triggers::CASCADE],
    lasting_spell_gains: &[LastingSpellGain {
        text: "As you cast spells from your hand this turn, they gain cascade.",
        gain: SpellGain { gains: spell_from_your_hand, ability: 0 },
        next: false,
    }],
    ..oracle::YIDRIS_MAELSTROM_WIELDER
};
