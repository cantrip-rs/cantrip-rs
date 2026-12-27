use cantrip_api::*;
use cantrip_mechanics::{copy, statics, targets, triggers};
use cantrip_oracle as oracle;

fn non_aura_enchantment_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Enchantment])
        && matches!(t, Target::Object(id) if !q.chars(id).has_subtype(Subtype::Aura))
}

/// "Other enchantment creatures you control": a creature that is an enchantment as the earlier layers made it.
fn other_enchantment_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && statics::other_enchantments_you_control(q, source, affected, so_far)
}

fn exile_and_copy_as_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let words = g.words(item.object);
    let (black, zombie) = (words.colors(ColorSet::of(Color::Black)), words.subtype(Subtype::Zombie));
    let values = g.copiable_values(card).sized(3, 3).colored(black).with_subtype(zombie).with_type(CardType::Creature);
    copy::exile_and_create_token_copy(g, item, card, values)
}

/// Menace (CR 702.111), given to the other enchantment creatures her controller controls too (CR 613.1f). The token is a copy of the card
/// as it was in the graveyard, except that it is 3/3, black and no other color, and a Zombie and a creature besides what it was (CR
/// 707.9b, 707.9d): all of it copiable. No token is made if the card is not exiled.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        exile_and_copy_as_a_zombie,
        "Whenever Anikthea enters or attacks, exile up to one target non-Aura enchantment card from your graveyard. Create a token that's a copy of that card, except it's a 3/3 black Zombie creature in addition to its other types.",
    )
    .targets(&[target(non_aura_enchantment_card_in_your_graveyard).optional()])],
    statics: &[static_ability(
        Layer::Ability,
        other_enchantment_creatures_you_control,
        statics::have_menace,
        "Other enchantment creatures you control have menace.",
    )],
    ..oracle::ANIKTHEA_HAND_OF_EREBOS
};
