use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Other legendary creatures you control" (CR 613.1f, 205.4a), judged on what the earlier layers made the object.
fn other_legendary_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && so_far.supertypes.legendary
}

/// "Whenever you play a legendary land or cast a legendary spell" (CR 305.1, 601.2i, 701.18a, 603.2): a land its controller
/// played (not one put onto the battlefield), or a spell they cast, legendary.
fn you_play_a_legendary_land_or_cast_a_legendary_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match triggers::land_played_by(me.controller, event) {
        Some(land) if q.chars(land).supertypes.legendary => Fired::PLAIN,
        _ => triggers::legendary_spell_you_cast(q, me, event),
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        other_legendary_creatures_you_control,
        statics::have_menace,
        "Other legendary creatures you control have menace.",
    )],
    abilities: &[triggered(
        when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), you_play_a_legendary_land_or_cast_a_legendary_spell),
        effects::draw_a_card_and_lose_1_life,
        "Whenever you play a legendary land or cast a legendary spell, you draw a card and you lose 1 life.",
    )],
    ..oracle::SHANID_SLEEPERS_SCOURGE
};
