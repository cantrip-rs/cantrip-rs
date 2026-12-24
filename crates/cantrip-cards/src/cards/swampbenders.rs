use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "... are Swamps in addition to their other types" (CR 205.1b, layer 4): the Swamp subtype is added to each land you control, every
/// other type kept. It gives the Swamp mana ability (CR 305.6), read through the source's text.
fn swamp_too(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.with(q.words(source).subtype(Subtype::Swamp));
}

/// "Swampbenders's power and toughness are each equal to the number of Swamps on the battlefield." (CR 613.4a): every player's Swamps,
/// not only the controller's, so it does not use `lands::count_you_control`. "Swamp" is read through this card's text (CR 612.2).
fn swamps_on_the_battlefield(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let swamp = q.words(source).subtype(Subtype::Swamp);
    let n = q.state().battlefield().iter().filter(|&&id| q.chars(id).has_subtype(swamp)).count() as i32;
    chars.power = Some(n);
    chars.toughness = Some(n);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            swamps_on_the_battlefield,
            "Swampbenders's power and toughness are each equal to the number of Swamps on the battlefield.",
        )
        .lost_pt(0, 0),
        static_ability(Layer::Type, statics::your_lands, swamp_too, "Lands you control are Swamps in addition to their other types."),
    ],
    ..oracle::SWAMPBENDERS
};
