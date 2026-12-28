use cantrip_api::*;
use cantrip_mechanics::statics::{base_mana_value, creature_too};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "As long as you control five or more enchantments, each other non-Aura enchantment you control is a creature in addition to its other types and has base power and base toughness each equal to its mana value.";

/// "As long as you control five or more enchantments, each other non-Aura enchantment you control" (CR 611.3a, 613.1d): counted as the
/// layers have them when this applies, after an effect that makes or unmakes enchantments (CR 613.8a: Enchanted Evening), Starfield of
/// Nyx and the ones this makes creatures among them. "Other": not Starfield itself.
fn others_with_five_enchantments(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    let you = state.obj(source).controller;
    affected != source
        && so_far.is(CardType::Enchantment)
        && !so_far.has_subtype(Subtype::Aura)
        && state.obj(affected).controller == you
        && state.battlefield().iter().filter(|&&id| state.obj(id).controller == you && q.chars(id).is(CardType::Enchantment)).count() >= 5
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Type, others_with_five_enchantments, creature_too, TEXT),
        static_ability_for_each(Layer::PtSet, others_with_five_enchantments, base_mana_value, TEXT).continues(),
    ],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::may_return_first_target_to_battlefield,
        "At the beginning of your upkeep, you may return target enchantment card from your graveyard to the battlefield.",
    )
    .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::STARFIELD_OF_NYX
};
