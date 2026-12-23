use cantrip_api::*;
use cantrip_mechanics::{bushido, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "As long as you control a legendary Samurai, this creature gets +1/+2 and has vigilance.";

/// "As long as you control a legendary Samurai" (CR 604.1, 613.1f): the source itself, while its controller controls a legendary
/// permanent that is a Samurai as this card's words read it (CR 612.2). The bonus and vigilance are one effect (CR 613.6).
fn itself_while_you_control_a_legendary_samurai(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = q.controller(source);
    let samurai = q.words(source).subtype(Subtype::Samurai);
    source == affected
        && q.state().battlefield().iter().any(|&id| {
            let chars = q.chars(id);
            q.controller(id) == you && chars.supertypes.legendary && chars.has_subtype(samurai)
        })
}

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)")],
    statics: &[
        static_ability(Layer::Ability, itself_while_you_control_a_legendary_samurai, statics::have_vigilance, TEXT),
        static_ability(Layer::PtModify, itself_while_you_control_a_legendary_samurai, statics::plus_pt::<1, 2>, TEXT).continues(),
    ],
    ..oracle::KONDAS_HATAMOTO
};
