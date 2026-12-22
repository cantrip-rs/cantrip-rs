use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, plus_pt};
use cantrip_mechanics::{bushido, library};
use cantrip_oracle as oracle;

const TEXT: &str = "Each other creature named Brothers Yamazaki gets +2/+2 and has haste.";

/// "If there are exactly two permanents named Brothers Yamazaki on the battlefield" (CR 704.5j, 201.2a), whoever controls them.
fn one_of_exactly_two(q: &dyn Query, _: &Asker, legend: ObjectId) -> bool {
    let name = q.card_id(&CARD);
    library::object_has_name(q, legend, name)
        && q.state().battlefield().iter().filter(|&&id| library::object_has_name(q, id, name)).count() == 2
}

/// "Each other creature named Brothers Yamazaki" (CR 201.2a), an opponent's too.
fn others_of_the_name(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && so_far.is(CardType::Creature) && so_far.name == "Brothers Yamazaki"
}

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)")],
    legend_rule_exempt: &[one_of_exactly_two],
    statics: &[
        static_ability(Layer::Ability, others_of_the_name, have_haste, TEXT),
        static_ability(Layer::PtModify, others_of_the_name, plus_pt::<2, 2>, TEXT).continues(),
    ],
    ..oracle::BROTHERS_YAMAZAKI
};
