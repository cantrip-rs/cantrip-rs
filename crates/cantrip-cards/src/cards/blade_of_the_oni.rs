use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, lands, reconfigure, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "Equipped creature has base power and toughness 5/5, has menace, and is a black Demon in addition to its other colors and types.";

/// "... is a black Demon in addition to its other colors and types" (CR 105.2, 613.1e, layer 5): black is added to its colours,
/// the word read through the card's text (CR 612.2); the Demon subtype is layer 4, `also_a`.
fn also_black(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.colors = chars.colors.with(view.words(source).color(Color::Black));
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        reconfigure::attach(mana("{2}{B}{B}"), "Reconfigure {2}{B}{B} ({2}{B}{B}: Attach this permanent to another target creature you control. Reconfigure only as a sorcery.)"),
        reconfigure::unattach(mana("{2}{B}{B}"), "Reconfigure {2}{B}{B} ({2}{B}{B}: Unattach this permanent. Reconfigure only if it is attached to a creature and only as a sorcery.)"),
    ],
    statics: &[
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
        // One effect across four layers (CR 613.6): the base power and toughness is 7b, so counters and other changes still apply.
        static_ability(Layer::Type, attached_object, statics::also_a::<{ lands::sub(Subtype::Demon) }>, TEXT),
        static_ability(Layer::Color, attached_object, also_black, TEXT).continues(),
        static_ability(Layer::Ability, attached_object, statics::have_menace, TEXT).continues(),
        static_ability(Layer::PtSet, attached_object, statics::base_pt::<5, 5>, TEXT).continues(),
    ],
    reconfigure: true,
    ..oracle::BLADE_OF_THE_ONI
};
