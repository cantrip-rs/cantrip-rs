use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

const CLUES_ARE_EQUIPMENT: &str = "Clues you control are Equipment in addition to their other types and have \"Equipped creature gets +2/+0\" and equip {2}.";

/// "and have "Equipped creature gets +2/+0" and equip {2}" (CR 613.1f, layer 6): both `delayed` abilities, in their printed order.
fn have_both_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::has_delayed_ability::<0>(view, source, chars);
    statics::has_delayed_ability::<1>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::investigate_twice,
        "When this enchantment enters, investigate twice. (To investigate, create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
    )],
    delayed: &[
        granted_static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 0>, "Equipped creature gets +2/+0"),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Type, statics::your_of_subtype::<{ lands::sub(Subtype::Clue) }>, statics::also_a::<{ lands::sub(Subtype::Equipment) }>, CLUES_ARE_EQUIPMENT),
        // CR 613.6: the effect that began in layer 4 applies to the same Clues in layer 6.
        static_ability(Layer::Ability, statics::itself, have_both_abilities, CLUES_ARE_EQUIPMENT).continues(),
    ],
    ..oracle::ARMED_WITH_PROOF
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
