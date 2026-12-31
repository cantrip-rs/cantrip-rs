use cantrip_api::*;
use cantrip_mechanics::statics::{self, wolf_or_werewolf};
use cantrip_oracle as oracle;

const TEXT: &str = "Each creature you control that's a Wolf or a Werewolf gets +1/+1 and has trample.";

/// "Each creature you control that's a Wolf or a Werewolf" (CR 205.3m, 613.4c): one that is both gets the bonus once (the ruling).
fn your_wolf_or_werewolf_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && wolf_or_werewolf(q, source, so_far)
}

/// Flash is a core keyword. "Gets +1/+1 and has trample" is one effect in two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, your_wolf_or_werewolf_creatures, statics::have_trample, TEXT),
        static_ability(Layer::PtModify, your_wolf_or_werewolf_creatures, statics::plus_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::HOWLPACK_RESURGENCE
};
