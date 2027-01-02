use cantrip_api::*;
use cantrip_mechanics::chosen_type::your_creatures_spells_and_cards;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Other creatures you control are Assassins ... The same is true for creature spells you control and creature cards you own
/// that aren't on the battlefield." (CR 205.1b, 611.3a, 613.1d): "other" leaves out Roshan himself.
fn others_of_yours_spells_and_cards(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    source != affected && your_creatures_spells_and_cards(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Type,
            others_of_yours_spells_and_cards,
            statics::also_a::<{ lands::sub(Subtype::Assassin) }>,
            "Other creatures you control are Assassins in addition to their other types. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.",
        )
        .everywhere(),
        static_ability(Layer::Ability, statics::face_down_creatures_you_control, statics::have_menace, "Face-down creatures you control have menace."),
    ],
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, triggers::permanent_you_control_turned_face_up),
        effects::draw_a_card_and_lose_1_life,
        "Whenever a permanent you control is turned face up, you draw a card and you lose 1 life.",
    )],
    ..oracle::ROSHAN_HIDDEN_MAGISTER
};
