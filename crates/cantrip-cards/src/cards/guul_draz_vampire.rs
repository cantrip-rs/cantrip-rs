use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

const TEXT: &str = "As long as an opponent has 10 or less life, this creature gets +2/+1 and has intimidate.";

/// "As long as an opponent has 10 or less life" (CR 611.3a) as a static ability's `StaticDef::affects`: only the source itself, and
/// only while one of its controller's opponents has 10 or less life. The layers ask again whenever characteristics are computed.
fn itself_while_an_opponent_has_10_or_less_life(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = q.state();
    statics::itself(q, source, affected, so_far) && state.opponents(state.obj(source).controller).any(|p| state.player(p).life <= 10)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            itself_while_an_opponent_has_10_or_less_life,
            statics::have_intimidate,
            TEXT,
        ),
        static_ability(
            Layer::PtModify,
            itself_while_an_opponent_has_10_or_less_life,
            statics::plus_pt::<2, 1>,
            TEXT,
        )
        .continues(),
    ],
    ..oracle::GUUL_DRAZ_VAMPIRE
};
