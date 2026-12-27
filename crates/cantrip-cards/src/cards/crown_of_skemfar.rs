use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Gets +1/+1 for each Elf you control" (CR 613.4c): every Elf permanent under the control of this Aura's controller, the
/// word read through the Aura's text (CR 612.2), counted again as characteristics are computed (the ruling, 2021-02-05).
fn plus_one_per_elf(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let elf = view.words(source).subtype(Subtype::Elf);
    let n = lands::count_you_control(view, source, &|c| c.has_subtype(elf));
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_reach, "Enchanted creature gets +1/+1 for each Elf you control and has reach."),
        static_ability(Layer::PtModify, attached_object, plus_one_per_elf, "Enchanted creature gets +1/+1 for each Elf you control and has reach.").continues(),
    ],
    abilities: &[ability(cost("{2}{G}"), effects::return_this_to_hand, "{2}{G}: Return this card from your graveyard to your hand.").from(ZoneKind::Graveyard)],
    ..oracle::CROWN_OF_SKEMFAR
};
