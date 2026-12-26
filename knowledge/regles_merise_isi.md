# Règles Merise (MCD) — référentiel ISI

## 1. Entités
- Nom au singulier : Client, Produit, Commande.
- Chaque entité a un identifiant unique `id` (souligné sur le MCD).
- Une entité représente un objet métier durable, pas un écran ni une action.
- Pas d'entité isolée : chacune participe à au moins une association.

## 2. Associations
- Nom : un verbe à l'infinitif (Passer, Contenir, Livrer, Regler).
- Une association peut porter des attributs, surtout dans le cas n-n.
- Elle se lit dans les deux sens.

## 3. Cardinalités (minimum, maximum)
La cardinalité écrite du côté d'une entité indique combien de fois UNE occurrence de
cette entité participe à l'association.

| Cardinalité | Lecture |
|-------------|---------|
| `0,1` | au plus une fois (facultatif) |
| `1,1` | exactement une fois (obligatoire) |
| `0,n` | zéro, une ou plusieurs fois |
| `1,n` | au moins une fois |

Exemple : `Client 0,n — Passer — 1,1 Commande`
- Un client passe zéro ou plusieurs commandes.
- Une commande est passée par un et un seul client.

## 4. Passage au modèle logique
| Cas | Résultat |
|-----|----------|
| n-n (`0,n`/`1,n` des deux côtés) | table associative, clé primaire composée |
| 1-n (`1,1` d'un côté, `n` de l'autre) | clé étrangère du côté `1,1` |
| `0,1` avec `n` | clé étrangère facultative du côté `0,1` |
| `1,1` avec `0,1` | clé étrangère du côté `1,1` |

## 5. Normalisation
- **1FN** : chaque attribut est atomique. Pas de liste dans une colonne
  (`telephones = "77..., 76..."` est interdit ; créer une entité Telephone).
- **2FN** : 1FN, et un attribut dépend de TOUTE la clé. Dans `Contenir`, `nom_produit`
  dépend du produit seul : il reste dans Produit.
- **3FN** : 2FN, et aucun attribut non clé ne dépend d'un autre attribut non clé.
  `ville_client` ne va pas dans Commande : elle dépend du client.

## 6. Données calculées et historiques
- Ne pas stocker ce qui se calcule : total d'une vente, âge, reste à payer.
- `prix_unitaire` porté par `Contenir` est permis : c'est le prix au moment de la vente,
  qui peut différer du prix actuel du produit.

## 7. Erreurs fréquentes à éviter
- Clé étrangère écrite comme attribut dans le MCD (`client_id` dans Commande).
- Cardinalités inversées : toujours relire la phrase « un X ... combien de Y ? ».
- Verbe vague (« avoir », « lier ») quand un verbe précis existe.
- Deux entités pour le même concept (Acheteur et Client).
- Notations `*`, `1..n` ou `N` : seules `0,1`, `1,1`, `0,n`, `1,n` sont admises.
