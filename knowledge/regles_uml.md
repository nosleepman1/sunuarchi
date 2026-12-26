# Règles UML 2.5 — SunuArchi

## 1. Cas d'utilisation
- Un acteur est un rôle externe (Client, Gerant, Livreur), jamais une personne précise.
- Titre : verbe à l'infinitif + complément (« Passer une commande »).
- Chaque `use_cases[].actor` reprend exactement un nom de `actors`.
- Identifiants uniques et ordonnés : UC1, UC2, UC3...
- `<<include>>` : comportement obligatoire et réutilisé (S'authentifier, Enregistrer le paiement).
- Ne pas créer un cas d'utilisation pour un détail technique (« Appeler l'API »).
- 5 à 8 cas sur un projet simple (10 à 20+ cas sur un projet multi-domaines), rangés dans l'ordre logique du parcours métier.

## 2. Classes
- Une classe par entité, avec les mêmes noms et attributs que le MCD.
- 1 à 3 méthodes métier par classe, en camelCase, sans paramètres :
  `calculerTotal()`, `validerPaiement()`, `verifierStock()`.
- Éviter les méthodes génériques (`create()`, `update()`, getters, setters).
- Correspondance des multiplicités : `0,1` = `0..1` ; `1,1` = `1` ;
  `0,n` = `0..*` ; `1,n` = `1..*`.
- Attention : en UML, la multiplicité se place à l'extrémité opposée à celle de Merise.
  Dans le JSON, toujours écrire les cardinalités selon la convention Merise.

## 3. Séquence
- Participants : les acteurs déclarés, puis `Interface`, `API`, `BaseDeDonnees`
  et, en cas de paiement, `Wave` ou `OrangeMoney`.
- Un participant garde exactement le même nom dans tous les messages.
- Décrire UN scénario principal complet, en 6 à 10 messages ordonnés (jusqu'à 15+ messages pour une plateforme multi-domaines).
- Toute requête importante a une réponse.
- Scénario type d'un paiement :
  1. Client → Interface : valide le panier
  2. Interface → API : POST /api/commandes
  3. API → BaseDeDonnees : enregistre la commande « en attente »
  4. API → Wave : demande de paiement
  5. Wave → API : confirmation
  6. API → BaseDeDonnees : enregistre le paiement
  7. API → Interface : commande confirmée

## 4. Activité
- Le diagramme est déduit de la liste des cas d'utilisation, dans leur ordre.
- Placer l'authentification en premier et la confirmation ou le suivi en dernier.

## 5. Endpoints REST
- Ressources au pluriel, en minuscules : `/api/produits`, `/api/commandes/{id}`.
- GET lit, POST crée, PUT ou PATCH modifie, DELETE supprime.
- Chaque endpoint correspond à au moins un cas d'utilisation.
