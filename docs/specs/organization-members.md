# Members of an organization (panel)

Status: approved by the user on 24 Dec 2026 with the recommendations below (M1 to M3), and built the
same day. Before it, the tables had roles (`owner`, `admin`, `member`), but the panel had no way to
add a second person, change a role or hand an organization over.

## What each role may do

| | Owner | Admin | Member |
| :--- | :--- | :--- | :--- |
| Money, projects, API keys, the name | yes | yes | no (as today) |
| See who is in the organization | yes | yes | names and roles only |
| Invite and remove members | yes | yes, members only | no |
| Change roles, invite or remove admins | yes | no | no |
| Make another owner | yes | no | no |
| Leave | yes, unless the only owner | yes | yes |

## Where

A page of its own, `/o/<pid>/members`, listed in the organization menu and in Find,
with a "Members" card linking to it in Organization settings.

```
(A) Arknox    Asha Studio v                 [ Find  Ctrl K ]        (AS)
----------------------------------------------------------------------------
Members                                                       [ + Invite ]
People who can open Asha Studio.

+--------------------------------------------------------------------------+
| (AS) Asha Sharma  (you)     asha@studio.example      Owner               |
| (RK) Ravi K                 ravi@studio.example      [ Admin  v ]   [:]  |
| (MD) Meera Das              meera@studio.example     [ Member v ]   [:]  |
+--------------------------------------------------------------------------+

Waiting invitations
+--------------------------------------------------------------------------+
| dev@studio.example          Member        Ends 31 Dec 2026          [:]  |
+--------------------------------------------------------------------------+

[:] of a person       Make owner... | Remove...        (your own row: Leave...)
[:] of an invitation  Send again | Cancel invitation
```

```
Invite someone                                          (dialog)
-------------------------------------------------------------
Email   [ ______________________________ ]
Role    (o) Member   Sees the organization. No money, no keys.
        ( ) Admin    Pays, manages projects, keys and members.
We send a link that works for 7 days.
                               ( Cancel )  ( Send invitation )
```

```
Remove Meera Das?                                       (dialog)
-------------------------------------------------------------
They can no longer open Asha Studio, from now on.
API keys stay: they belong to the organization. Revoke any
key Meera knows.  [ Open API keys ]
                                      ( Cancel )  ( Remove )
```

```
Make Ravi K an owner?                                   (dialog)
-------------------------------------------------------------
An owner can do everything, remove you included.
You stay an owner until you leave.
Code we mailed to a***@studio.example   [ ______ ]
                                  ( Cancel )  ( Make owner )
```

The link in the mail opens `/join#<token>`:

```
                     Join Asha Studio
        Asha Sharma invited you as a Member.
        This invitation is for d***@studio.example.

   signed out                [ Sign in ]  [ Create an account ]
   signed in, that address   [ Join ]     ( Not now )
   signed in, another one    You are signed in as x@example.org.
                             [ Sign out and use the invited address ]
   ended, cancelled or used  This invitation no longer works.
                             Ask for a new one.
```

## Flow

1. An owner or admin sends an invitation. The answer is the same whether or not the address has an
   Arknox account. The mail goes out in the inviter's language.
2. The person opens the link, signs in or creates an account with that address, and presses Join.
   The link proves the address, so a new account needs no second verification mail, and an
   invited person gets no organization of their own unless they create one.
3. They land on the organization's Home. The inviter sees them in the list.

- **Loading** skeleton rows; **error** the usual message with Retry; **alone** the list shows you and
  one line: "Only you can open this organization. Invite someone." with the button.
- **Role lost** while the page is open: the panel's usual message, and the page loads again.
- **Phone:** each person is a card; role and menu at its end; Invite stays at the top.
- Right to left: the layout mirrors; addresses stay left to right.

## Safety

- The token is random, only its hash is kept, it is in the address after `#`, works once, for that
  address only, and ends after 7 days. "Send again" makes a new one and ends the old.
- At most 20 waiting invitations for an organization, and the coded rate limit of the panel's
  writes. A suspended organization cannot invite.
- The last owner can neither leave nor be removed or made less, also when two owners try at once
  (the organization's row is locked).
- Removing takes effect at once: membership is read on every request.
- Each change writes an activity row, which staff see on the client's Activity tab.

## Parts

coss ui, all in the panel already: Table, Card, Badge, Select, Menu, Dialog, AlertDialog, RadioGroup,
Field, OTP field, Skeleton.

## Data and API

Table `organization_invitations` (`pid`, organization, email, role, token hash, invited by, ends,
accepted or cancelled at). `GET /organizations/{org}/members`; `PATCH` and `DELETE
.../members/{user pid}`; `POST .../leave`; `POST`, `DELETE .../invitations[/{pid}]`,
`POST .../invitations/{pid}/resend`; `POST /invitations/view` and `/invitations/accept` with the
token in the body. New mail `organization_invitation` in English, Hindi and Arabic.

Built as `src/members.rs` with `controllers/members.rs`, and in the panel `pages/Members.tsx`,
`pages/MemberDialogs.tsx` and `auth/Join.tsx`. Beyond the outline above:

- `POST .../members/{user}/owner/code` mails the code, `POST .../members/{user}/owner` `{code}` uses
  it. The code (`account_codes`, purpose `make_owner`) names the person and the organization, so it
  serves nobody else.
- `POST /invitations/register` `{token, name, password}` opens a checked account without an
  organization of its own, joins and signs in; `account_exists` when the address has one.
- Mail limits, over all organizations: 50 invitations a day by one person, 5 a day to one address,
  and a minute between two to the same address (`invitation_limit`).
- An invitation that ended stays in the list for 30 days, marked "Ended", and can be sent again.
- Removing a person, or giving them a smaller role, ends the invitations they sent that they may no
  longer send.
- While an organization is suspended its invitations are not mailed and their links do not work.
- Names in the mail are written so that no mail app makes a link of them, and the inviter's checked
  address stands beside the name: the mail goes to people who did not ask for it.
- Accepting marks an unchecked address as checked: the link came to that mailbox.
- Audit rows `organization.member_invited` (also for "Send again"), `invitation_cancelled`,
  `member_joined`, `role_changed`, `owner_made`, `member_removed`, `member_left`.
- An owner can make another owner an admin or member, or remove them, without a code. Asking for the
  code there too would protect owners from a stolen session of one of them; not decided.

## Decisions (user, 24 Dec 2026)

| # | Question | Decision |
| :-- | :--- | :--- |
| M1 | Where? | A page of its own |
| M2 | May admins invite? | Members only; admins and owners are the owner's choice |
| M3 | Making another owner asks for a mailed code? | Yes: it is how an organization is handed over, and customers have no authenticator |
