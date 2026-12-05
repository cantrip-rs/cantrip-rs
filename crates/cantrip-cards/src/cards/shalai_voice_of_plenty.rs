use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Planeswalkers you control, and other creatures you control" (CR 613.1f, layer 6): every planeswalker its controller
/// controls - "other" is not printed on that clause - and every creature its controller controls but itself, each judged on
/// what the earlier layers made it, so a permanent that enters later is covered at once and nothing is once it leaves.
fn your_planeswalkers_and_other_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_planeswalkers(q, source, affected, so_far) || statics::other_creatures_you_control(q, source, affected, so_far)
}

/// Flying comes from the printed characteristics (CR 702.9). "You, planeswalkers you control, and other creatures you control
/// have hexproof" (CR 702.11b, 702.11c): the player half is a player keyword ability of the permanent
/// (`statics::YOU_HAVE_HEXPROOF`), the permanents' half a layer-6 static ability. "{4}{G}{G}: Put a +1/+1 counter on each
/// creature you control" puts them on every creature its controller controls as it resolves, Shalai among them, all at once
/// (CR 122.1, 608.2).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{G}{G}"),
        effects::plus_one_counter_on_each_creature_you_control,
        "{4}{G}{G}: Put a +1/+1 counter on each creature you control.",
    )],
    player_keywords: &[statics::YOU_HAVE_HEXPROOF],
    statics: &[static_ability(
        Layer::Ability,
        your_planeswalkers_and_other_creatures,
        statics::have_hexproof,
        "You, planeswalkers you control, and other creatures you control have hexproof.",
    )],
    ..oracle::SHALAI_VOICE_OF_PLENTY
};
