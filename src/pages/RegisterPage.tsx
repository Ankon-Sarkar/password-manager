import RegisterForm from "../components/features/auth/RegisterForm";

export default function RegisterPage() {
  return (
    <div className="flex items-center justify-center min-h-screen bg-gray-50 dark:bg-gray-950 px-4">
      <div className="w-full max-w-sm">
        <div className="text-center mb-8">
          <h1 className="text-3xl font-bold text-gray-900 dark:text-gray-100">
            Password Vault
          </h1>
          <p className="text-gray-500 dark:text-gray-400 mt-2">
            Create your vault with a master password
          </p>
        </div>
        <div className="bg-white dark:bg-gray-900 rounded-xl shadow-sm border border-gray-200 dark:border-gray-700 p-6">
          <RegisterForm />
        </div>
      </div>
    </div>
  );
}
