use cantrip_api::*;
use cantrip_mechanics::effects::return_this_card_to_battlefield;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_oracle as oracle;

/// "Sacrifice two Blood tokens" (CR 701.21a, 111.10g): a Blood token the controller controls. The cost sees to the control; a
/// Blood token is a token with the subtype Blood (CR 205.3g).
fn blood(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.obj(id).token && q.chars(id).has_subtype(Subtype::Blood)
}

/// "Whenever this creature deals combat damage to a player, create a Blood token." (CR 510.2, 603.2): the token is made under
/// the ability's controller as the trigger resolves, one per hit.
/// "This creature can't block." (CR 604.1). Flying is kept beside it.
/// "{B}, Sacrifice two Blood tokens: Return this card from your graveyard to the battlefield." (CR 113.6b, 602.2b): it functions
/// only from the graveyard, and the mana and the two sacrifices are paid together as the cost (CR 118.3).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    abilities: &[
        triggered(DEALS_COMBAT_DAMAGE_TO_PLAYER, |g, item| tokens::create_blood(g, item.controller), "Whenever this creature deals combat damage to a player, create a Blood token."),
        ability(Cost::mana(mana("{B}")).and(sacrifice(2, blood)), return_this_card_to_battlefield, "{B}, Sacrifice two Blood tokens: Return this card from your graveyard to the battlefield.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::FALKENRATH_FOREBEAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
