use cantrip_api::*;
use cantrip_mechanics::{attach, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on that creature and create a Blood token." (CR 122.1a, 111.10g): one resolution, so the counter
/// and the Blood token come from the same effect; the counter goes on the Knight that dealt the damage (the trigger's subject).
fn counter_on_that_knight_and_a_blood_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::put_counter_on_that_creature(g, item, CounterKind::PlusOne)?;
    tokens::create_blood(g, item.controller)
}

/// "Menace (This creature can't be blocked except by two or more creatures.)" (CR 702.111), "Lifelink (Damage dealt by this
/// creature also causes its controller to gain that much life.)" (CR 702.15).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Menace, Keyword::Lifelink]),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deals_combat_damage_to_player_about_it::<{ lands::sub(Subtype::Knight) }>),
        counter_on_that_knight_and_a_blood_token,
        "Whenever a Knight you control deals combat damage to a player, put a +1/+1 counter on that creature and create a Blood token.",
    )],
    ..oracle::EXSANGUINATOR_CAVALRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
