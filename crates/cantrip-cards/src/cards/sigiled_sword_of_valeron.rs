use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::combat::{choose_attack_target, create_attacking};
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{also_a, have_vigilance, plus_pt};
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever equipped creature attacks, create a 2/2 white Knight creature token with vigilance that's attacking" (CR 508.4): the
/// controller chooses what the token attacks as it enters attacking, a lone candidate taken without asking. With nothing to attack
/// it enters, not attacking.
fn a_knight_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let token = g.card_id(&tokens::KNIGHT);
    match choose_attack_target(g, item.controller, item.object)? {
        Some(defender) => {
            create_attacking(g, item.controller, token, false, &[defender])?;
        }
        None => {
            g.create_tokens(token, item.controller, 1, false)?;
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ATTACKS, triggers::equipped_creature_attacks),
            a_knight_attacking,
            "Whenever equipped creature attacks, create a 2/2 white Knight creature token with vigilance that's attacking.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Type, attached_object, also_a::<{ lands::sub(Subtype::Knight) }>, "Equipped creature is a Knight in addition to its other types."),
        static_ability(Layer::Ability, attached_object, have_vigilance, "Equipped creature has vigilance.").continues(),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.").continues(),
    ],
    ..oracle::SIGILED_SWORD_OF_VALERON
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];
