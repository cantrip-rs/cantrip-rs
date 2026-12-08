use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "During your turn, each non-Equipment artifact and non-Aura enchantment you control with mana value 4 or greater is a 4/4
/// Elemental creature in addition to its other types and has indestructible, haste, and [the trigger]." One ability, one
/// effect in three layers (CR 613.6): the creature and Elemental types are added in layer 4 (CR 613.1d, 205.1b: it keeps its
/// other types), indestructible, haste and the trigger are granted in layer 6 (CR 613.1f), and the base power and toughness 4/4
/// is set in layer 7b (CR 613.4b), each to the permanents the layer-4 part made creatures, even once the ability has been taken
/// away from Bello during the turn (the 2024-07-26 ruling). The ability is only on while its controller is the active player
/// (CR 604.1), asked again whenever characteristics are computed. Equipment and Aura are artifact and enchantment types (CR
/// 301.5, 303.4), no word of the text a text-changing effect can change; Elemental is (CR 612.2).
const TEXT: &str = "During your turn, each non-Equipment artifact and non-Aura enchantment you control with mana value 4 or greater is a 4/4 Elemental creature in addition to its other types and has indestructible, haste, and \"Whenever this creature deals combat damage to a player, draw a card.\"";

/// "each non-Equipment artifact and non-Aura enchantment you control with mana value 4 or greater", during its controller's turn,
/// as the layers before have it (the mana value is the printed one, CR 202.3, settled with the copiable values).
fn qualifying_permanents(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let controller = q.controller(source);
    q.state().turn.active == controller
        && q.controller(affected) == controller
        && ((so_far.is(CardType::Artifact) && !so_far.has_subtype(Subtype::Equipment))
            || (so_far.is(CardType::Enchantment) && !so_far.has_subtype(Subtype::Aura)))
        && q.mana_value(affected, so_far) >= 4
}

/// "... has indestructible, haste, and [the trigger]" (CR 613.1f, layer 6): the three abilities of the one grant, in one part
/// of the effect since a continuing part follows its earlier one in a later layer (CR 613.6).
fn has_indestructible_haste_and_the_trigger(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_indestructible(view, source, chars);
    statics::have_haste(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature deals combat damage to a player, draw a card.",
    )],
    statics: &[
        static_ability(Layer::Type, qualifying_permanents, statics::also_a_creature_and_a::<{ lands::sub(Subtype::Elemental) }>, TEXT),
        static_ability(Layer::Ability, qualifying_permanents, has_indestructible_haste_and_the_trigger, TEXT).continues(),
        static_ability(Layer::PtSet, qualifying_permanents, statics::base_pt::<4, 4>, TEXT).continues(),
    ],
    ..oracle::BELLO_BARD_OF_THE_BRAMBLES
};
