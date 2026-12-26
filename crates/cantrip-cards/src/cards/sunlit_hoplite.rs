use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "As long as you control an Elspeth planeswalker" (CR 604.1, 205.3j).
fn itself_while_you_control_an_elspeth_planeswalker(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let elspeth = q.words(source).subtype(Subtype::Elspeth);
    let you = q.controller(source);
    source == affected
        && q.state().battlefield().iter().any(|&id| {
            let chars = q.chars(id);
            q.controller(id) == you && chars.is(CardType::Planeswalker) && chars.has_subtype(elspeth)
        })
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::itself_during_your_turn, statics::have_first_strike, "During your turn, this creature has first strike."),
        static_ability(
            Layer::PtModify,
            itself_while_you_control_an_elspeth_planeswalker,
            statics::plus_pt::<1, 0>,
            "This creature gets +1/+0 as long as you control an Elspeth planeswalker.",
        ),
    ],
    ..oracle::SUNLIT_HOPLITE
};
